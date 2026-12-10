# M406B Compressor/Limiter: plugin

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow.

The 1969 M406B as a VST3 / CLAP plugin (and standalone), and its DSP alone for the Ward-Beck Audio Tap and the XTM's
COMPRESSOR rack (WebAssembly, through Ward-Beck-Plugin-Core `wbs-inserts`).

| Control | Positions (from the manual, MANUALS/1969 - M406B - P4 … P8) |
|---|---|
| THRESHOLD | +8 … −12 dBm in 2 dB steps (0 dBm = −20 dBFS) |
| COMPRESSION | 2:1, 3:1, 5:1, 10:1, L (limit, 20:1); attack 10 ms, 100 µs in L; 25 dB range |
| VU / GR | the meter shows output or gain reduction |
| RECOVERY | 1 … 5 = ¼, ½, 1, 3, 5 s |
| DE-ESS | 0 … 8 dB more detector gain at 6 kHz |
| INSERT | the control circuit in (the amplifier stays in, unity gain); the lamp beside it |

    cargo test
    cargo xtask bundle wbs-m406b --release
    cargo run --release --features standalone --bin wbs-m406b-standalone
