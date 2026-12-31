# M406B Compressor/Limiter — plugin manual

The Ward-Beck M406B (1968|1) is a unity-gain console compressor/limiter with stepped switches: a
threshold, four compression slopes and a limit position, a recovery time, and a de-esser that lifts the high
frequencies into the control circuit. Its INSERT key switches the control circuit, not the amplifier. This plugin is
that module as a VST3 / CLAP plugin and a standalone program, drawn as its front panel. The same DSP runs as an
insert in the Ward-Beck Audio Tap and the XTM.

## Install

Free. No key, no activation.

| OS | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3` | `~/.clap` |
| Windows | `C:\Program Files\Common Files\VST3` | `C:\Program Files\Common Files\CLAP` |
| macOS | `/Library/Audio/Plug-Ins/VST3` or `~/Library/Audio/Plug-Ins/VST3` | `/Library/Audio/Plug-Ins/CLAP` or `~/Library/Audio/Plug-Ins/CLAP` |

Copy `wbs-m406b.vst3` and `wbs-m406b.clap` there and rescan in the host.

Standalone: `wbs-m406b-standalone` opens the panel in a window without a DAW. It uses JACK when JACK is running and
falls back to no audio otherwise. Useful flags (`--help` lists all):

- `--backend dummy` runs the panel with no audio device; `--backend alsa` (Linux), `coreaudio` (macOS), `wasapi` (Windows)
- `--input-device` / `--output-device` pick the devices for ALSA, CoreAudio and WASAPI (no input is connected unless one is named)
- `--connect-jack-inputs system:capture_1,system:capture_2` wires the JACK inputs
- `--sample-rate` (default 48000) and `--period-size` (default 512); JACK sets its own

Build from this folder:

```bash
cargo xtask bundle wbs-m406b --release                                  # target/bundled/wbs-m406b.vst3 and .clap
cargo run --release --features standalone --bin wbs-m406b-standalone     # the standalone
```

## The panel

![The M406B panel at its default settings, controls numbered](manual/panel.png)

The panel stands upright as in the console: the WBS badge and model number at the top, the WBS logo at the bottom
right (a click opens ward-beck.ca). Two controls are concentric: the VU / GR key sits in the centre of the
COMPRESSION ring, and DE-ESS is the small knob on the RECOVERY ring (RECOVERY reads round the top of its dial,
DE-ESS round the bottom).

## Controls

Panel dBm are dBFS + 20: 0 dBm is −20 dBFS, the console's nominal level.

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | THRESHOLD | +8 … −12 dBm, 11 steps of 2 dB | 0 dBm (−20 dBFS) | Where compression starts. Clockwise lowers it: more of the programme is compressed. |
| 2 | COMPRESSION (ring) | 2:1, 3:1, 5:1, 10:1, L | 2:1 | Slope above the threshold, attack 10 ms. L is limit: 20:1 with a 100 µs attack. Gain reduction stops at 25 dB. |
| 3 | VU / GR (key in the COMPRESSION centre) | GR / VU | GR (out) | What the readout (6) shows; the legend under the ring follows it. Audio is unchanged. |
| 4 | RECOVERY (ring) | positions 1 … 5 = ¼, ½, 1, 3, 5 s | 2 (½ s) | Release time. Short for speech, long for music so the level does not pump. |
| 5 | DE-ESS (small knob on RECOVERY) | 0, 2, 4, 6, 8 dB | 0 dB | Boosts 6 kHz (peaking, Q 0.9) in the detector only, so sibilance compresses harder. The audio path is not equalised. |
| 6 | GR / VU readout | text | GR 0.0 dB | GR: gain reduction, the most in the last audio block. VU: output peak + 20 (0 = −20 dBFS); with no audio −100.0. |
| 7 | Lamp (red) | lamp | on | Lit while INSERT is in (the control circuit is in), whether or not it is compressing. |
| 8 | INSERT | in / out | in | Control circuit in. Out: no gain reduction, the audio passes at unity. |

## Pressed in

![The M406B panel with VU / GR pressed in](manual/panel-pressed.png)

VU / GR is in (INSERT was in already): the legend under COMPRESSION reads VU and the readout shows the output level.

## Signal flow

```mermaid
flowchart LR
  IN[input] --> INS{INSERT}
  INS -- out --> OUT[output, unity]
  INS -- in --> SUM[detector: the channels summed]
  SUM --> DE[DE-ESS: 6 kHz boost 0 … 8 dB]
  DE --> CMP[THRESHOLD, COMPRESSION slope, 10 ms or 100 µs attack, RECOVERY, 25 dB max]
  CMP --> GAIN[one gain for all channels]
  IN --> GAIN
  GAIN --> OUT
```

## Operating tips

- Knobs and rings are stepped switches: drag up / down (Shift = fine), scroll moves one position per notch, double-click returns the default. Hovering shows the name and value. Grab the small DE-ESS knob near its centre, the RECOVERY ring at its edge.
- Push-buttons latch: click to toggle. Pressed in is on; the cap sits lower and darker.
- For a peak ceiling, use L with a short RECOVERY and the THRESHOLD a few steps above where the programme normally sits.
- For speech, start at 3:1, ½ s, then add DE-ESS 2 dB at a time until the S sounds stop jumping out.
- There is no make-up gain: the module runs at unity, so bring the level up after it.

## In the Ward-Beck Audio Tap

The Tap and the XTM's COMPRESSOR rack run this crate's DSP (`wbs-m406b` built with `default-features = false`) through
Ward-Beck-Plugin-Core `inserts` as module `M406B`; the XTM runs it as WebAssembly on a router input. The settings are
the same switch positions (THRESHOLD 0 … 10, COMPRESSION 0 … 4, RECOVERY 0 … 4, DE-ESS 0 … 4, INSERT, VU / GR). Its
meters add a `vu` reading for the M406M meter that stands beside it in the rack.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Formats | VST3, CLAP, standalone |
| Channels | stereo in / out, or mono in / out |
| Sample rates | any the host runs (the de-ess filter and time constants follow the rate) |
| Latency | 0 samples |
| Parameters | 6 |
| Version | 26.12.30 |
| IDs | CLAP `ca.ward-beck.m406b`; VST3 category Fx / Dynamics |

## Troubleshooting

- **No gain reduction.** INSERT is out (the lamp is dark), or the level is under THRESHOLD. 0 dBm is −20 dBFS; turn THRESHOLD clockwise to go lower.
- **Stereo with little reduction on wide material.** The detector hears the channels summed, so content that is out of phase between left and right partly cancels there and compresses less.
- **The readout says VU −100.0.** No audio is reaching the plugin; check the track's input and routing.
- **The host does not list the plugin.** Check the file is in the VST3 / CLAP folder above (the `.vst3` is a folder bundle; copy all of it) and rescan.
- **Standalone shows the panel but passes no audio (Linux).** JACK is not running, so it fell back to no audio. Start JACK, or run `--backend alsa --input-device <name> --output-device <name>`.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
