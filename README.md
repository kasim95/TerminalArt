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
# List all animations
terminal-art list

# Get info + usage for a specific animation
terminal-art info fireplace

# Play the fireplace animation
terminal-art play fireplace

# Play the Matrix with Katakana characters at 20 FPS
terminal-art play matrix --charset katakana --speed 20

# Ocean at sunset with a storm
terminal-art play ocean --time sunset --storm

# Starfield with warp speed and 400 stars
terminal-art play starfield --stars 400 --warp

# Aurora borealis in rainbow color
terminal-art play aurora --aurora-color rainbow

# Your pet cat named Luna
terminal-art play pet --pet-type cat --pet-name Luna
```

Press **`q`** or **`Ctrl+C`** to exit any animation.

---

## Commands

### `terminal-art list`

Lists all available animations with their emoji and description.

```
  🎨 Terminal Art — Available Animations
  ━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
  fireplace     🔥 A cozy fireplace with dancing flames
  ocean         🌊 Ocean waves with fish, a boat, and a sun or moon
  pet           🐱 An adorable ASCII pet that walks, sits, and plays
  pikachu       ⚡ Pikachu with animated lightning bolts
  matrix        💻 The Matrix digital rain — follow the white rabbit
  starfield     ✨ Fly through a 3D starfield at warp speed
  snow          ❄️  Snowflakes falling and accumulating on the ground
  aurora        🌌 Aurora borealis — the northern lights dance
  dvd           📀 Classic DVD logo bouncing around the terminal
```

### `terminal-art info <name>`

Shows detailed usage information for a specific animation.

```bash
terminal-art info ocean
```

### `terminal-art play <name> [OPTIONS]`

Plays an animation. See **Global Options** and animation-specific options below.

---

## All Animations

| Name        | Description                                         | Animation-Specific Args                                         |
|-------------|-----------------------------------------------------|-----------------------------------------------------------------|
| `fireplace` | 🔥 Doom-fire algorithm with true-color heat         | `--intensity`, `--wind`                                         |
| `ocean`     | 🌊 Animated waves, fish, boat, day/night sky        | `--time`, `--storm`, `--wind`                                   |
| `pet`       | 🐱 ASCII pet that walks, sits, yawns, speaks        | `--pet-type`, `--pet-name`                                      |
| `pikachu`   | ⚡ Pikachu ASCII art with animated lightning        | *(none)*                                                        |
| `matrix`    | 💻 Digital rain with configurable character set     | `--charset`                                                     |
| `starfield` | ✨ 3D perspective starfield with warp mode          | `--stars`, `--warp`                                             |
| `snow`      | ❄️ Snowflakes + accumulation physics                | `--intensity`, `--wind`                                         |
| `aurora`    | 🌌 Northern lights with undulating sine-wave bands  | `--aurora-color`                                                |
| `dvd`       | 📀 Bouncing DVD logo, changes color on each bounce  | *(none)*                                                        |

---

## Global Options

These options work with `terminal-art play <name>`:

| Option            | Default    | Description                                      |
|-------------------|------------|--------------------------------------------------|
| `-s, --speed FPS` | `30`       | Frames per second (1–120). Higher = faster.      |
| `--intensity`     | `medium`   | `low`, `medium`, `high` — for fireplace & snow   |
| `--wind`          | `none`     | `none`, `left`, `right` — for fireplace, snow    |
| `--time`          | `day`      | `day`, `sunset`, `night` — for ocean             |
| `--storm`         | *(off)*    | Enable stormy ocean                              |
| `--pet-type`      | `cat`      | `cat`, `dog`, `bunny`                            |
| `--pet-name`      | `Pixel`    | Name displayed above the pet                    |
| `--charset`       | `katakana` | `ascii`, `katakana`, `binary`, `mixed` for matrix|
| `--stars`         | `200`      | Number of stars in the starfield                |
| `--warp`          | *(off)*    | Warp speed mode for starfield                   |
| `--aurora-color`  | `green`    | `green`, `blue`, `purple`, `rainbow`            |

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

Add at the top of the file:
```rust
pub mod myanimation;
```

### 3. Add a factory in `create_animation()`

In the `create_animation()` match:
```rust
"myanimation" => Some(Box::new(myanimation::MyAnimation::new())),
```

### 4. Add an entry to `get_registry()`

In the `get_registry()` vec:
```rust
AnimationEntry {
    name: "myanimation",
    description: "✨ My awesome new animation",
    extra_help: "  No extra arguments.",
},
```

### 5. Rebuild

```bash
cargo build --release
terminal-art list         # should show your animation
terminal-art play myanimation
```

---

## Tips & Tricks

- **Terminal size**: Resize your terminal for best results. Most animations look great at 80×24 or larger. Fullscreen is ideal.
- **True color**: Make sure your terminal supports 24-bit color (RGB). iTerm2, Alacritty, kitty, Windows Terminal all support it.
- **Speed recommendations**:
  - `fireplace`: 20–40 FPS for realistic flames
  - `matrix`: 15–25 FPS for classic feel
  - `snow`: 20–30 FPS
  - `starfield`: 30–60 FPS (warp mode looks best at 60)
  - `dvd`: 30 FPS (default is perfect)
  - `aurora`: 15–20 FPS for smooth waves
  - `pet`: 15–20 FPS
- **Exit**: Always press **`q`** or **`Ctrl+C`** — the terminal will be properly restored.
- **Performance**: The diff-renderer only writes changed cells, making even complex animations CPU-efficient.

---

## Architecture

```
src/
  main.rs                  — CLI parsing (clap), animation loop, diff renderer
  animations/
    mod.rs                 — Animation trait, Cell/Frame types, registry
    fireplace.rs           — Doom fire algorithm
    ocean.rs               — Wave simulation with fish and boat
    pet.rs                 — State-machine driven ASCII pet
    pikachu.rs             — Static art + animated lightning
    matrix.rs              — Column-based digital rain
    starfield.rs           — 3D perspective projection
    snow.rs                — Particle system with accumulation
    aurora.rs              — Multi-band sine-wave aurora
    dvd.rs                 — Bouncing logo with collision detection
```

---

## License

MIT © Terminal Art Contributors
