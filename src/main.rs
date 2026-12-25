use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, MouseEventKind};
use crossterm::terminal::{enable_raw_mode, disable_raw_mode, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};
use crossterm::execute;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style, Stylize};
use ratatui::widgets::Paragraph;
use ratatui::text::{Line, Span};
use ratatui::Terminal;
use std::io::stdout;
use std::time::Duration;

const MAX_ITER: u32 = 200;
const RAMP: [char; 11] = [' ', '.', ',', ':', ';', '-', '=', '+', '*', '#', '@'];

#[derive(Clone, Copy)]
struct Julia {
    cx: f64,
    cy: f64,
    half_width: f64,
    center_x: f64,
    center_y: f64,
}

impl Julia {
    fn new() -> Self {
        Self {
            cx: -0.7,
            cy: 0.27015,
            half_width: 1.75,
            center_x: 0.0,
            center_y: 0.0,
        }
    }

    fn half_height(&self, cols: usize, rows: usize) -> f64 {
        self.half_width * rows as f64 / cols.max(1) as f64
    }

    fn zoom_in(&mut self) {
        self.half_width = (self.half_width / 2.0).max(0.01);
    }

    fn zoom_out(&mut self) {
        self.half_width = (self.half_width * 2.0).min(50.0);
    }

    fn pan(&mut self, dx: f64, dy: f64) {
        self.center_x += dx * (self.half_width * 0.2);
        self.center_y += dy * (self.half_width * 0.2);
    }
}

fn iteration_count(x: f64, y: f64, cx: f64, cy: f64, max_iter: u32) -> u32 {
    let (mut zx, mut zy) = (x, y);
    for i in 0..max_iter {
        let zx2 = zx * zx - zy * zy;
        let zy2 = 2.0 * zx * zy;
        zx = zx2 + cx;
        zy = zy2 + cy;
        if zx * zx + zy * zy > 4.0 {
            return i;
        }
    }
    max_iter
}

#[cfg(test)]
fn is_in_julia(x: f64, y: f64, cx: f64, cy: f64, max_iter: u32) -> bool {
    iteration_count(x, y, cx, cy, max_iter) == max_iter
}

fn char_for_iter(iter: u32, max_iter: u32) -> char {
    if iter >= max_iter {
        return '█';
    }
    let idx = (iter as usize * (RAMP.len() - 1)) / max_iter as usize;
    RAMP[idx.min(RAMP.len() - 1)]
}

fn screen_point(j: &Julia, col: usize, row: usize, cols: usize, rows: usize) -> (f64, f64) {
    let hh = j.half_height(cols, rows);
    let x = j.center_x - j.half_width + (col as f64 + 0.5) * (2.0 * j.half_width) / cols as f64;
    let y = j.center_y + hh - (row as f64 + 0.5) * (2.0 * hh) / rows as f64;
    (x, y)
}

struct TerminalGuard;

impl TerminalGuard {
    fn new() -> Self {
        enable_raw_mode().unwrap();
        let mut out = stdout();
        execute!(out, EnterAlternateScreen, Clear(ClearType::All), Hide).unwrap();
        Self
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let mut out = stdout();
        execute!(out, Show, LeaveAlternateScreen).unwrap();
        disable_raw_mode().unwrap();
    }
}

fn header_line(j: &Julia) -> Line<'static> {
    let zoom = 1.75 / j.half_width;
    let zoom_str = format!("x{:.2}", zoom);
    Line::from(vec![
        Span::styled("julia", Style::default().fg(Color::Yellow).bold()),
        Span::raw("  c=("),
        Span::styled(format!("{:.6}", j.cx), Style::default().fg(Color::Cyan)),
        Span::raw(", "),
        Span::styled(format!("{:.6}", j.cy), Style::default().fg(Color::Cyan)),
        Span::raw(")  zoom "),
        Span::styled(zoom_str, Style::default().fg(Color::Green)),
        Span::raw("  center=("),
        Span::styled(
            format!("{:.4},{:.4}", j.center_x, j.center_y),
            Style::default().fg(Color::Magenta),
        ),
        Span::raw(")  keys: arrows=pan  +/- zoom  i/k=im j/l=re  q=quit"),
    ])
}

fn grid_line(j: &Julia, row: usize, cols: usize, rows: usize) -> Line<'static> {
    let mut spans: Vec<Span> = Vec::new();
    let mut current_char = ' ';
    let mut current_count = 0usize;
    let mut current_style = Style::default();

    for col in 0..cols {
        let (x, y) = screen_point(j, col, row, cols, rows);
        let iter = iteration_count(x, y, j.cx, j.cy, MAX_ITER);
        let ch = char_for_iter(iter, MAX_ITER);
        let style = if iter >= MAX_ITER {
            Style::default().fg(Color::Black).bold()
        } else if iter < 10 {
            Style::default().fg(Color::Yellow).bold()
        } else {
            Style::default().fg(Color::Yellow)
        };

        if ch == current_char && style == current_style {
            current_count += 1;
        } else {
            if current_count > 0 {
                spans.push(Span::styled(current_char.to_string().repeat(current_count), current_style));
            }
            current_char = ch;
            current_count = 1;
            current_style = style;
        }
    }

    if current_count > 0 {
        spans.push(Span::styled(current_char.to_string().repeat(current_count), current_style));
    }

    Line::from(spans)
}

fn main() -> std::io::Result<()> {
    let _guard = TerminalGuard::new();
    let mut julia = Julia::new();

    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    loop {
        terminal.draw(|frame| {
            let area = frame.area();
            let chunks = Layout::default()
                .constraints(vec![Constraint::Length(1), Constraint::Min(1)])
                .split(area);
            let cols = chunks[1].width as usize;
            let rows = chunks[1].height as usize;

            let header = Paragraph::new(header_line(&julia));
            frame.render_widget(header, chunks[0]);

            let mut lines: Vec<Line> = Vec::new();
            for row in 0..rows {
                lines.push(grid_line(&julia, row, cols, rows));
            }
            let grid = Paragraph::new(lines);
            frame.render_widget(grid, chunks[1]);
        })?;

        if event::poll(Duration::from_millis(16))? {
            match event::read()? {
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Left => julia.pan(-1.0, 0.0),
                    KeyCode::Right => julia.pan(1.0, 0.0),
                    KeyCode::Up => julia.pan(0.0, 1.0),
                    KeyCode::Down => julia.pan(0.0, -1.0),
                    KeyCode::Char('+') | KeyCode::Char('=') => julia.zoom_in(),
                    KeyCode::Char('-') => julia.zoom_out(),
                    KeyCode::Char('i') => julia.cy += 0.05,
                    KeyCode::Char('k') => julia.cy -= 0.05,
                    KeyCode::Char('j') => julia.cx -= 0.05,
                    KeyCode::Char('l') => julia.cx += 0.05,
                    _ => {}
                },
                Event::Mouse(m) => match m.kind {
                    MouseEventKind::ScrollUp => julia.zoom_in(),
                    MouseEventKind::ScrollDown => julia.zoom_out(),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn far_point_escapes() {
        // Point far from the Julia set should escape quickly.
        let iter = iteration_count(5.0, 5.0, -0.7, 0.27015, MAX_ITER);
        assert!(iter < MAX_ITER);
    }

    #[test]
    fn origin_escapes_for_classic_c() {
        // (0,0) escapes for c=(-0.7, 0.27015): this is the classic Julia
        // set parameter, not a Mandelbrot-set point, so the origin is not
        // in the Julia set.
        assert!(!is_in_julia(0.0, 0.0, -0.7, 0.27015, MAX_ITER));
    }

    #[test]
    fn char_mapping_is_ordered() {
        // More escaped => more intense char.
        let c_low = char_for_iter(1, MAX_ITER);
        let c_mid = char_for_iter(MAX_ITER / 2, MAX_ITER);
        let c_high = char_for_iter(MAX_ITER - 1, MAX_ITER);
        let idx = |c| RAMP.iter().position(|x| *x == c).unwrap();
        assert!(idx(c_low) < idx(c_mid));
        assert!(idx(c_mid) < idx(c_high));
        assert_eq!(char_for_iter(MAX_ITER, MAX_ITER), '█');
    }

    #[test]
    fn char_mapping_monotonic_in_iter() {
        let mut prev_idx = 0usize;
        for iter in (0..MAX_ITER).step_by(10) {
            let idx = RAMP.iter().position(|x| *x == char_for_iter(iter, MAX_ITER)).unwrap();
            assert!(idx >= prev_idx);
            prev_idx = idx;
        }
    }
}
