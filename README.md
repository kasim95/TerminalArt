# Terminal Art

```
  ████████╗███████╗██████╗ ███╗   ███╗██╗███╗   ██╗ █████╗ ██╗      █████╗ ██████╗ ████████╗
  ╚══██╔══╝██╔════╝██╔══██╗████╗ ████║██║████╗  ██║██╔══██╗██║     ██╔══██╗██╔══██╗╚══██╔══╝
     ██║   █████╗  ██████╔╝██╔████╔██║██║██╔██╗ ██║███████║██║     ███████║██████╔╝   ██║
     ██║   ██╔══╝  ██╔══██╗██║╚██╔╝██║██║██║╚██╗██║██╔══██║██║     ██╔══██║██╔══██╗   ██║
     ██║   ███████╗██║  ██║██║ ╚═╝ ██║██║██║ ╚████║██║  ██║███████╗██║  ██║██║  ██║   ██║
     ╚═╝   ╚══════╝╚═╝  ╚═╝╚═╝     ╚═╝╚═╝╚═╝  ╚═══╝╚═╝  ╚═╝╚══════╝╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝

        █████╗ ██████╗ ████████╗
       ██╔══██╗██╔══██╗╚══██╔══╝
       ███████║██████╔╝   ██║
       ██╔══██║██╔══██╗   ██║
       ██║  ██║██║  ██║   ██║
       ╚═╝  ╚═╝╚═╝  ╚═╝   ╚═╝
```

> **Beautiful terminal animations for your CLI — built in Rust**

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

---

## Description

`terminal-art` is a collection of stunning, interactive terminal animations. Whether you want a
cozy fireplace on a cold evening, the mesmerizing Matrix rain, or a bouncing DVD logo that hits
the corner, terminal-art has you covered.

All animations run in an alternate screen buffer (non-destructive), support terminal resizing,
and use a diff-render approach for efficiency — only changed cells are written to the terminal.

---

## Installation

### From source

```bash
git clone https://github.com/yourname/terminal-art.git
cd terminal-art
cargo build --release
# Binary is at target/release/terminal-art
```

### Install to PATH

```bash
cargo install --path .
```

### Requirements

- Rust 1.75+
- A true-color terminal (iTerm2, kitty, Windows Terminal, GNOME Terminal, etc.)

---

## Quick Start

```bash
# List all 27 animations
terminal-art list

# Each animation has its own --help showing only its relevant options
terminal-art play ocean --help

# Play with animation-specific flags
terminal-art play fireplace --intensity high --wind right
terminal-art play ocean --time sunset --storm
terminal-art play pet --pet-type dog --pet-name Rex
terminal-art play matrix --charset binary --speed 25
terminal-art play starfield --stars 400 --warp
terminal-art play aurora --aurora-color rainbow
terminal-art play snow --intensity high --wind left

# New algorithm visualizations
terminal-art play conway --speed 15
terminal-art play sorting --speed 40
terminal-art play dijkstra --speed 20
terminal-art play mandelbrot --speed 15

# Audio / abstract
terminal-art play equalizer
terminal-art play tesseract
terminal-art play fluid
terminal-art play oscilloscope
terminal-art play shockwave

# System / backend
terminal-art play logstash
terminal-art play minionclash

# New additions
terminal-art play aegis          # 🛡️  Pulsing Aegis shield with embers
terminal-art play megabonk       # 🧱 Autonomous Breakout game
terminal-art play mario          # 🍄 Side-scrolling Mario platformer
terminal-art play snake          # 🐍 AI-driven snake hunting apples
terminal-art play pipes          # 🪠 Classic Windows pipes screensaver
terminal-art play wormhole       # 🌀 Space tunnel warp effect
terminal-art play noise
terminal-art play dvd
```

Press **`q`** or **`Ctrl+C`** to exit any animation.

---

## Commands

### `terminal-art list`

Lists all 27 available animations with their emoji and description.

### `terminal-art info <name>`

Shows usage information for a specific animation.

```bash
terminal-art info ocean
```

### `terminal-art play <name> [OPTIONS]`

Each animation has its **own subcommand** with only its relevant flags. Use `--help` on any animation to see exactly what it accepts:

```bash
terminal-art play ocean --help
# Usage: terminal-art play ocean [OPTIONS]
# Options:
#   -s, --speed <SPEED>    [default: 30]
#       --time <TIME>      [default: day]  [possible values: day, sunset, night]
#       --storm
#       --wind <WIND>      [default: none] [possible values: none, left, right]
```

The `--speed` flag (FPS, 1–120) is available on every animation.

---

## All Animations

### Classic & Nature

| Name        | Description                                         | Args                              |
|-------------|-----------------------------------------------------|-----------------------------------|
| `fireplace` | 🔥 Doom-fire algorithm with true-color heat         | `--intensity`, `--wind`           |
| `ocean`     | 🌊 Animated waves, fish, boat, day/night sky        | `--time`, `--storm`, `--wind`     |
| `pet`       | 🐱 ASCII pet that walks, sits, yawns, speaks        | `--pet-type`, `--pet-name`        |
| `pikachu`   | ⚡ Pikachu ASCII art with animated lightning        | —                                 |
| `matrix`    | 💻 Digital rain with configurable character set     | `--charset`                       |
| `starfield` | ✨ 3D perspective starfield with warp mode          | `--stars`, `--warp`               |
| `snow`      | ❄️  Snowflakes + accumulation physics               | `--intensity`, `--wind`           |
| `aurora`    | 🌌 Northern lights with undulating sine-wave bands  | `--aurora-color`                  |
| `dvd`       | 📀 Bouncing DVD logo, changes color on each bounce  | —                                 |

### Algorithms & Logic in Motion

| Name        | Description                                                       | Args |
|-------------|-------------------------------------------------------------------|------|
| `conway`    | 🧬 Conway's Game of Life — cells live and die by neighbor rules   | —    |
| `sorting`   | 📊 Sorting Algorithm Race — merge sort vs quick sort side by side | —    |
| `dijkstra`  | 🗺️  Dijkstra's Pathfinding — search wave expanding through a maze | —    |

### Minimalist & Abstract

| Name           | Description                                                           | Args |
|----------------|-----------------------------------------------------------------------|------|
| `mandelbrot`   | 🌀 Continuous deep zoom into the Mandelbrot set, pulsing with color   | —    |
| `tesseract`    | 🧊 Rotating wireframe 4D hypercube projected onto your terminal       | —    |
| `fluid`        | 💨 Smoke simulation using a simplified Navier-Stokes fluid model      | —    |
| `noise`        | 🏔️  Scrolling procedural terrain — snow peaks, forests, ocean         | —    |
| `wormhole`     | 🌀 Fly through a spiraling space tunnel at warp speed                 | —    |

### Audio & Frequency Visualizers

| Name           | Description                                                         | Args |
|----------------|---------------------------------------------------------------------|------|
| `equalizer`    | 🎵 Frequency spectrum bars with peak dots and simulated beat drops  | —    |
| `oscilloscope` | 〰️  CRT-style oscilloscope with interfering, phasing sine waves     | —    |
| `shockwave`    | 💥 Bass-drop shockwaves radiating outward from the center           | —    |

### System & Backend

| Name        | Description                                                                | Args |
|-------------|----------------------------------------------------------------------------|------|
| `logstash`  | 📋 Raw log lines flying in, filtered, and emerging as structured JSON      | —    |

### Gaming & Fantasy

| Name          | Description                                                           | Args |
|---------------|-----------------------------------------------------------------------|------|
| `minionclash` | ⚔️  MOBA lane battle — blue and red minions clash in the center       | —    |
| `aegis`       | 🛡️  Glowing Aegis — pulsing shield relic with embers                  | —    |
| `megabonk`    | 🧱 MegaBonk — autonomous Breakout game with blocks, ball, particles   | —    |
| `mario`       | 🍄 Mario — side-scrolling platformer with platforms, coins, goombas   | —    |
| `snake`       | 🐍 Snake — AI-driven snake hunting apples on a grid                   | —    |
| `pipes`       | 🪠 Pipes — classic screensaver pipes with box-drawing corners         | —    |

---

## How to Add a New Animation

### 1. Create the animation file

Create `src/animations/myanimation.rs`:

```rust
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct MyAnimation {
    // Internal state here
    tick: u64,
}

impl MyAnimation {
    pub fn new() -> Self {
        MyAnimation { tick: 0 }
    }
}

impl Animation for MyAnimation {
    fn name(&self) -> &'static str { "myanimation" }
    fn description(&self) -> &'static str { "✨ My awesome new animation" }

    fn update(&mut self, frame: u64, width: u16, height: u16, config: &AnimationConfig) {
        self.tick = frame;
        // Update internal state based on frame number and terminal size
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize;
        let h = height as usize;

        // Fill frame with cells
        // frame[row][col] = Cell { ch: '*', fg: Color::White, bg: Color::Black };

        frame
    }
}
```

### 2. Register the module in `src/animations/mod.rs`

Add `pub mod myanimation;` at the top.

### 3. Add a factory in `create_animation()`

```rust
"myanimation" => Some(Box::new(myanimation::MyAnimation::new())),
```

### 4. Add an entry to `get_registry()`

```rust
AnimationEntry {
    name: "myanimation",
    description: "✨ My awesome new animation",
    extra_help: "  No extra arguments.",
},
```

### 5. Add a `PlayAnim` variant in `src/main.rs`

```rust
/// ✨ My awesome new animation
Myanimation {
    #[arg(short, long, default_value = "30")] speed: u64,
    // add any custom flags here
},
```

And handle it in `play_anim_to_config()`.

### 6. Rebuild

```bash
cargo build --release
terminal-art list         # should show your animation
terminal-art play myanimation --help
terminal-art play myanimation
```

---

## Tips & Tricks

- **Terminal size**: Resize your terminal for best results. Most animations look great at 80×24 or larger. Fullscreen is ideal.
- **True color**: Make sure your terminal supports 24-bit color (RGB). iTerm2, Alacritty, kitty, Windows Terminal all support it.
- **Speed recommendations**:
  - `fireplace`: 20–40 FPS · `matrix`: 15–25 FPS · `snow`: 20–30 FPS
  - `starfield`: 30–60 FPS (warp looks best at 60) · `dvd`: 30 FPS
  - `aurora`: 15–20 FPS · `pet`: 15–20 FPS · `conway`: 10–20 FPS
  - `sorting`: 30–60 FPS · `dijkstra`: 15–30 FPS · `mandelbrot`: 15–20 FPS
  - `equalizer`: 30–60 FPS · `tesseract`: 30 FPS · `fluid`: 20–30 FPS
  - `logstash`: 20–30 FPS · `minionclash`: 20–30 FPS · `noise`: 20–30 FPS
  - `oscilloscope`: 30–60 FPS · `shockwave`: 30–60 FPS
  - `aegis`: 30 FPS · `megabonk`: 30–60 FPS · `mario`: 15 FPS
  - `snake`: 10–15 FPS · `pipes`: 15–25 FPS · `wormhole`: 30–60 FPS
- **Exit**: Always press **`q`** or **`Ctrl+C`** — the terminal will be properly restored.
- **Performance**: The diff-renderer only writes changed cells, making even complex animations CPU-efficient.

---

## Architecture

```
src/
  main.rs                  — CLI (clap), per-animation subcommands, animation loop, diff renderer
  animations/
    mod.rs                 — Animation trait, Cell/Frame types, registry & factory
    fireplace.rs           — Doom fire algorithm
    ocean.rs               — Wave simulation with fish and boat
    pet.rs                 — State-machine driven ASCII pet
    pikachu.rs             — Static art + animated lightning
    matrix.rs              — Column-based digital rain
    starfield.rs           — 3D perspective projection
    snow.rs                — Particle system with accumulation
    aurora.rs              — Multi-band sine-wave aurora
    dvd.rs                 — Bouncing logo with collision detection
    conway.rs              — Conway's Game of Life cellular automaton
    sorting.rs             — Side-by-side merge sort vs quick sort race
    dijkstra.rs            — Dijkstra pathfinding wave on random maze grid
    mandelbrot.rs          — Deep fractal zoom with breathing color shift
    equalizer.rs           — Simulated audio spectrum bars with beat drops
    tesseract.rs           — 4D hypercube rotating and projected to 2D
    fluid.rs               — Navier-Stokes smoke with buoyancy & turbulence
    logstash.rs            — Log pipeline with particle flow visualization
    minionclash.rs         — MOBA lane battle with combat particles
    noise.rs               — Layered procedural terrain with color biomes
    oscilloscope.rs        — CRT-style overlapping sine wave display
    shockwave.rs           — Concentric shockwave rings from beat drops
    aegis.rs               — Pulsing shield relic with glow rings & embers
    megabonk.rs            — Autonomous Breakout: ball, paddle, blocks, particles
    mario.rs               — Side-scrolling Mario: platforms, coins, goombas, pipes
    snake.rs               — Greedy AI snake hunting apples on a grid
    pipes.rs               — Classic screensaver pipes with box-drawing chars
    wormhole.rs            — Perspective tunnel with rotating rings & stars
```

---

## License

MIT © Terminal Art Contributors
