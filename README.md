# Guitar rustTuner

Guitar rustTuner is a terminal-based guitar tuner built with Rust. It captures audio
from a microphone, detects the pitch, identifies one of the six standard
tuning strings, and shows how far the detected note is from the target
frequency.

The interface is rendered with Ratatui and includes a large note display, a
cents-based tuning needle, and an average reading from the previous played
note.

## Features

- Real-time pitch detection
- Standard E guitar tuning:
  - E2 - 82.41 Hz
  - A2 - 110.00 Hz
  - D3 - 146.83 Hz
  - G3 - 196.00 Hz
  - B3 - 246.94 Hz
  - E4 - 329.63 Hz
- Cents difference in the range `-50` to `+50`
- Green indication when the note is within 3 cents of the target
- Smoothed live readings and last-note average
- Noise gate to ignore quiet input
- Terminal UI with `q` to quit

## How it works

1. The application reads mono microphone input.
2. Audio is processed in 4096-sample windows using the McLeod pitch detection
   algorithm.
3. RMS volume is checked before pitch analysis.
4. Detected frequencies are matched to the standard guitar string ranges.
5. The cents difference is calculated as:

   `1200 * log2(detected_frequency / target_frequency)`

6. Ratatui receives the result through a channel and updates the terminal UI.

## Requirements

- Rust and Cargo (edition 2024)
- A working microphone and terminal
- Audio support for your operating system

### Linux

By default, the Linux build captures audio through `parec`. It requires
PulseAudio or PipeWire with its PulseAudio compatibility tools installed.

To build with CPAL and ALSA instead, enable the `alsa` feature:

```bash
cargo run --features alsa
```

The ALSA build requires system development libraries for ALSA. For example,
on Debian/Ubuntu:

```bash
sudo apt install libasound2-dev
```

On macOS or Windows, the application uses CPAL directly.

## Build and run

Clone the repository and start the tuner from the project directory:

```bash
cargo run
```

For an optimized build:

```bash
cargo build --release
./target/release/rust-tuner
```

Press `Q` to exit the application.

## Project structure

```text
src/
├── main.rs    Application loop and terminal event handling
├── audio.rs   Microphone capture and audio-platform integration
├── tuner.rs   String ranges, cents calculation, and reading smoothing
└── ui.rs      Ratatui interface and tuning needle
```

## Dependencies

- [CPAL](https://crates.io/crates/cpal) - cross-platform audio input
- [pitch-detection](https://crates.io/crates/pitch-detection) - McLeod pitch
  detection
- [Ratatui](https://crates.io/crates/ratatui) - terminal user interface
- [tui-big-text](https://crates.io/crates/tui-big-text) - large terminal text
- [Crossterm](https://crates.io/crates/crossterm) - terminal events
