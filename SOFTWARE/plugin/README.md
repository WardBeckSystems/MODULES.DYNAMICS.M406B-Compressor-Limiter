# M406B Compressor/Limiter: plugin

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow. Tests: [TEST.md](TEST.md).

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

    cargo test --locked --no-default-features    # the signal path, as the release runs it (all tests: TEST.md)
    cargo xtask bundle wbs-m406b --release
    cargo run --release --features standalone --bin wbs-m406b-standalone

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.
