# julia-browser

Terminal browser for the Julia set — pan, zoom, and retune the parameter `c` live,
rendered as ASCII density characters. Rust + ratatui + crossterm.

```
cargo build --release
./target/release/julia-browser
```

## Controls

- Arrow keys: pan · `+`/`-` (or `=`): zoom · mouse wheel: zoom
- `i` / `k`: imaginary part of c ±0.05 · `j` / `l`: real part of c ±0.05
- `q` / Esc: quit

## How it was built

The entire implementation in `src/` was written by **Majorana-1** — SyzygyResearch's
1.716 bpw quantized "main" variant of thinkingmachines' **Inkling-2-Mini** — running as
the coding model inside an autonomous **opencode** agent loop on 2026-12-25, driving an
OpenAI-compatible llama.cpp endpoint that served the model from its GGUF (the Syzygy
`llama.cpp-mach` fork, build 257c8b1, full offload). No human touched the code.

### Timing

- 19:17:15 CET — lane start
- 20:16:46 CET — lane exit 0 (end-watcher fired on the model's own LANE-DONE)
- **Total: 59 minutes 31 seconds**, empty scaffold → committed tree, single session.

### What the model did, in order (from the continuous lane log)

1. Read the brief and the empty project scaffold, planned the crate.
2. Wrote `src/main.rs` (259 lines) in one shot: ratatui app, crossterm input,
   escape-time iteration, ASCII density ramp, 4 unit tests.
3. First build failed with 8 compile errors; it diagnosed and fixed every one itself
   (crossterm/ratatui imports, `Clear`/`Show`/`Hide` usage, `event::poll` duration).
4. `cargo test`: 3/4. The failing test was its **own** — it had asserted the origin
   lies inside the Julia set for the classic parameter `c = -0.7 + 0.27015i`. Rather
   than weaken the assertion it went to first principles and ran the orbit numerically:
   the origin **escapes at iteration 95** (|z|² = 17.11) for this c. Test premise wrong,
   not the renderer — it fixed the test.
5. Release build: 854,304-byte binary, 4/4 tests green.
6. Committed the code (correctly left the gitignored report out of the tree) and wrote
   its lane report ending `LANE-DONE`.

### Provenance

- **Task** (human, ayourtch): "Try it with opencode and give it a task to make a
  browser for the Julia fractal in the terminal using ratatui."
- **Model**: SyzygyResearch/Majorana-1, 1.716 bpw GGUF (5,708,831,072 bytes), a quant
  of thinkingmachines/Inkling-2-Mini (Apache-2.0). The engine materializes 2.81B BF16
  parameters at load — the modelopt packing is dequantized; "26.07B text params" is the
  pre-compression base count.
- **Agent loop**: opencode, one session, no continue rounds. The loop prompt
  ("Continue if you have next steps, or stop and ask") was injected between steps; the
  model never stalled or looped.
- **Harness**: lane wrapper with a 1 h wall cap (59.5 min used), gate = release build
  exits 0 + `cargo test` + a usage report; an end-watcher fired on LANE-FINAL. The
  log was kept append-only and continuous specifically to capture loop-shaped failures
  — none occurred: every log round is distinct work.
- **Verification** (human, post-hoc): the gate was recounted independently — build
  exit 0, binary byte size matches the model's claim exactly, `cargo test` 4/4, clean
  tree. The model's LANE-DONE claims matched the recount.
- **This README, the repo and the push**: apchat-agent (the assistant). `src/main.rs`,
  `Cargo.toml` and `Cargo.lock` are the model's work as committed at lane end
  (51a8a70), unmodified.

## License

MIT — machine-generated code, gate-reviewed (build + tests) by humans.
