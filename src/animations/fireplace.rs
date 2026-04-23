use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, Intensity, Wind, new_frame};

struct Ember {
    x: f64, y: f64,
    vx: f64, vy: f64,
    life: u8,
    heat: u8,
}

pub struct Fireplace {
    buffer: Vec<Vec<u8>>,
    embers: Vec<Ember>,
}

impl Fireplace {
    pub fn new() -> Self {
        Fireplace { buffer: Vec::new(), embers: Vec::new() }
    }

    fn hearth_bounds(w: usize, h: usize) -> (usize, usize, usize, usize) {
        let hx1 = w / 4;
        let hx2 = 3 * w / 4;
        let htop = (h / 8).max(2);
        let hbottom = h.saturating_sub(2);
        (hx1, hx2, htop, hbottom)
    }

    fn heat_to_cell(heat: u8) -> Cell {
        let (fg, bg, ch) = match heat {
            0..=15    => (Color::Black,                           Color::Black,                           ' '),
            16..=35   => (Color::Rgb { r: 40,  g: 0,   b: 0   }, Color::Black,                           '\u{00B7}'),
            36..=60   => (Color::Rgb { r: 100, g: 0,   b: 0   }, Color::Rgb { r: 20,  g: 0,   b: 0   }, '\u{2591}'),
            61..=85   => (Color::Rgb { r: 180, g: 20,  b: 0   }, Color::Rgb { r: 60,  g: 0,   b: 0   }, '\u{2591}'),
            86..=110  => (Color::Rgb { r: 220, g: 60,  b: 0   }, Color::Rgb { r: 100, g: 10,  b: 0   }, '\u{2592}'),
            111..=135 => (Color::Rgb { r: 255, g: 100, b: 0   }, Color::Rgb { r: 140, g: 30,  b: 0   }, '\u{2592}'),
            136..=165 => (Color::Rgb { r: 255, g: 155, b: 10  }, Color::Rgb { r: 200, g: 60,  b: 0   }, '\u{2593}'),
            166..=195 => (Color::Rgb { r: 255, g: 200, b: 50  }, Color::Rgb { r: 220, g: 100, b: 0   }, '\u{2593}'),
            196..=225 => (Color::Rgb { r: 255, g: 240, b: 120 }, Color::Rgb { r: 255, g: 160, b: 30  }, '\u{2588}'),
            _         => (Color::Rgb { r: 255, g: 255, b: 220 }, Color::Rgb { r: 255, g: 220, b: 100 }, '\u{2588}'),
        };
        Cell { ch, fg, bg }
    }

    fn brick_color(y: usize, xi: usize) -> Color {
        // Alternating brick pattern with mortar
        if (y + xi / 4) % 2 == 0 {
            Color::Rgb { r: 140, g: 60, b: 40 }
        } else {
            Color::Rgb { r: 110, g: 45, b: 30 }
        }
    }
}

impl Animation for Fireplace {
    fn name(&self) -> &'static str { "fireplace" }
    fn description(&self) -> &'static str { "🔥 A cozy fireplace with dancing flames" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, config: &AnimationConfig) {
        let w = width as usize;
        let h = height as usize;
        if w == 0 || h == 0 { return; }

        if self.buffer.len() != h || self.buffer.first().map(|r| r.len()) != Some(w) {
            self.buffer = vec![vec![0u8; w]; h];
            self.embers.clear();
        }

        let (hx1, hx2, _htop, hbottom) = Self::hearth_bounds(w, h);
        let max_heat: u8 = match config.intensity {
            Intensity::Low    => 180,
            Intensity::Medium => 220,
            Intensity::High   => 255,
        };
        let wind: i32 = match config.wind {
            Wind::Left  => -1,
            Wind::Right =>  1,
            Wind::None  =>  0,
        };

        let mut rng = rand::thread_rng();

        // Seed heat only within the hearth opening (bottom two rows)
        let log_row = hbottom.saturating_sub(1);
        for row in &[log_row, hbottom.min(h - 1)] {
            for x in hx1..hx2 {
                if x < w {
                    self.buffer[*row][x] = if rng.gen_bool(0.88) {
                        rng.gen_range(max_heat.saturating_sub(35)..=max_heat)
                    } else {
                        rng.gen_range(0..=15)
                    };
                }
            }
        }
        // Ensure outside hearth stays cold
        for row in 0..h {
            for x in 0..hx1 { self.buffer[row][x] = 0; }
            for x in hx2..w { self.buffer[row][x] = 0; }
        }

        let cooling: u32 = match config.intensity {
            Intensity::Low    => 5,
            Intensity::Medium => 3,
            Intensity::High   => 2,
        };

        // Propagate fire upward within hearth
        for y in 0..h.saturating_sub(1) {
            for x in hx1..hx2 {
                if x >= w { continue; }
                let b0 = self.buffer[y + 1][x] as u32;
                let bl = if x > hx1    { self.buffer[y + 1][x - 1] as u32 } else { b0 };
                let br = if x < hx2 - 1 { self.buffer[y + 1][x + 1] as u32 } else { b0 };
                let avg = (b0 + bl + br + b0) / 4;
                let cool = rng.gen_range(0..cooling * 2);
                let dest_x = ((x as i32 + wind).max(hx1 as i32) as usize).min(hx2 - 1).min(w - 1);
                self.buffer[y][dest_x] = avg.saturating_sub(cool) as u8;
            }
        }

        // Spawn embers from hot cells
        for x in hx1..hx2 {
            if x >= w { continue; }
            let heat = self.buffer[log_row.min(h - 1)][x];
            if heat > 100 && rng.gen_bool(0.04) {
                self.embers.push(Ember {
                    x: x as f64, y: log_row as f64,
                    vx: rng.gen_range(-0.6..0.6),
                    vy: rng.gen_range(-0.8..-0.2),
                    life: rng.gen_range(15..50),
                    heat: rng.gen_range(80..180),
                });
            }
        }

        for e in self.embers.iter_mut() {
            e.x += e.vx;
            e.y += e.vy;
            e.vx += rng.gen_range(-0.1..0.1);
            e.vy += 0.03; // slight gravity
            e.heat = e.heat.saturating_sub(3);
            if e.life > 0 { e.life -= 1; }
        }
        self.embers.retain(|e| e.life > 0 && e.x >= 0.0 && e.x < w as f64 && e.y >= 0.0 && e.y < h as f64);
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        let w = width as usize; let h = height as usize;
        if w == 0 || h == 0 { return frame; }

        let (hx1, hx2, htop, hbottom) = Self::hearth_bounds(w, h);
        let pillar_w = (w / 16).max(2).min(5);

        // ── Ambient room background: warm glow near hearth ───────────────
        for y in 0..h {
            for x in 0..w {
                let cx = (x as f64 - (hx1 + hx2) as f64 / 2.0).abs();
                let cy = (y as f64 - hbottom as f64 / 2.0).abs();
                let dist = (cx * cx + cy * cy).sqrt() / (w as f64 * 0.6).max(1.0);
                let glow = (1.0 - dist.min(1.0)).powi(2);
                let r = (12.0 + glow * 30.0) as u8;
                let g = (4.0  + glow * 10.0) as u8;
                let b = (2.0  + glow * 2.0)  as u8;
                frame[y][x].bg = Color::Rgb { r, g, b };
                frame[y][x].fg = Color::Rgb { r, g, b };
                frame[y][x].ch = ' ';
            }
        }

        // ── Fire inside hearth ───────────────────────────────────────────
        for (y, row) in self.buffer.iter().enumerate().take(h) {
            for x in hx1..hx2 {
                if x >= w { continue; }
                let heat = row[x];
                if heat > 15 {
                    frame[y][x] = Self::heat_to_cell(heat);
                }
            }
        }

        // ── Stone pillars (sides of hearth) ─────────────────────────────
        let pillar_top = htop.saturating_sub(2);
        for y in pillar_top..=hbottom.min(h - 1) {
            // Left pillar
            for xi in 0..pillar_w {
                let px = hx1.saturating_sub(pillar_w) + xi;
                if px < w {
                    let col = Self::brick_color(y, xi);
                    let ch = if xi == pillar_w - 1 { '│' } else { ' ' };
                    let fg = if xi == pillar_w - 1 { Color::Rgb { r: 80, g: 40, b: 25 } } else { col };
                    frame[y][px] = Cell { ch, fg, bg: col };
                }
            }
            // Right pillar
            for xi in 0..pillar_w {
                let px = hx2 + xi;
                if px < w {
                    let col = Self::brick_color(y, xi);
                    let ch = if xi == 0 { '│' } else { ' ' };
                    let fg = if xi == 0 { Color::Rgb { r: 80, g: 40, b: 25 } } else { col };
                    frame[y][px] = Cell { ch, fg, bg: col };
                }
            }
        }

        // ── Mantle (shelf above hearth) ──────────────────────────────────
        if htop >= 2 {
            let mantle_row = htop - 1;
            let mantle_top = htop - 2;
            let mantle_left = hx1.saturating_sub(pillar_w);
            let mantle_right = (hx2 + pillar_w).min(w);
            let stone = Color::Rgb { r: 120, g: 100, b: 80 };
            let stone_top = Color::Rgb { r: 150, g: 130, b: 110 };
            if mantle_row < h {
                for x in mantle_left..mantle_right {
                    frame[mantle_row][x] = Cell { ch: '▄', fg: stone, bg: Color::Rgb { r: 12, g: 4, b: 2 } };
                }
            }
            if mantle_top < h {
                for x in mantle_left..mantle_right {
                    frame[mantle_top][x] = Cell { ch: '▀', fg: stone_top, bg: Color::Rgb { r: 12, g: 4, b: 2 } };
                }
            }
        }

        // ── Hearth opening top (arch) ────────────────────────────────────
        if htop < h {
            for x in hx1..hx2 {
                if x >= w { continue; }
                let dark = Color::Rgb { r: 8, g: 2, b: 0 };
                frame[htop][x] = Cell { ch: '▄', fg: dark, bg: Color::Rgb { r: 12, g: 4, b: 2 } };
            }
        }

        // ── Grate (vertical bars) ────────────────────────────────────────
        let grate_row = hbottom.saturating_sub(1);
        if grate_row < h && grate_row > htop {
            let iron = Color::Rgb { r: 60, g: 60, b: 65 };
            let iron_dark = Color::Rgb { r: 20, g: 20, b: 22 };
            for x in hx1..hx2 {
                if x >= w { continue; }
                let ch = if (x - hx1) % 2 == 0 { '│' } else { ' ' };
                let bg = frame[grate_row][x].bg;
                frame[grate_row][x] = Cell { ch, fg: iron, bg: if ch == '│' { iron_dark } else { bg } };
            }
        }

        // ── Logs at base ─────────────────────────────────────────────────
        let log_row = hbottom.saturating_sub(2);
        if log_row < h && log_row > htop {
            let log_len = ((hx2 - hx1) / 3).max(4);
            let lx1 = hx1 + (hx2 - hx1) / 4;
            let lx2 = lx1 + log_len;
            let log_dark  = Color::Rgb { r: 60,  g: 30, b: 10 };
            let log_light = Color::Rgb { r: 90,  g: 50, b: 20 };
            let knot      = Color::Rgb { r: 110, g: 55, b: 15 };
            for x in lx1..lx2.min(w) {
                let rel = x - lx1;
                let (ch, fg) = if rel == 0 || rel == log_len - 1 {
                    (')', log_dark)
                } else if rel == log_len / 2 {
                    ('○', knot)
                } else {
                    ('═', log_light)
                };
                let bg = frame[log_row][x].bg;
                frame[log_row][x] = Cell { ch, fg, bg };
            }
            // Second crossed log
            let lx3 = lx1 + log_len / 3;
            let lx4 = lx3 + log_len;
            let log2 = Color::Rgb { r: 75, g: 40, b: 15 };
            for x in lx3..lx4.min(w) {
                let rel = x - lx3;
                let (ch, fg) = if rel == 0 || rel == log_len - 1 {
                    ('(', log_dark)
                } else if rel == log_len / 2 {
                    ('○', knot)
                } else {
                    ('═', log2)
                };
                if frame[log_row][x].ch == ' ' || frame[log_row][x].ch == '═' {
                    let bg = frame[log_row][x].bg;
                    frame[log_row][x] = Cell { ch, fg, bg };
                }
            }
        }

        // ── Hearth floor ─────────────────────────────────────────────────
        if hbottom < h {
            let stone = Color::Rgb { r: 80, g: 60, b: 45 };
            let stone2 = Color::Rgb { r: 60, g: 45, b: 30 };
            for x in hx1..hx2.min(w) {
                let col = if (x - hx1) % 3 == 0 { stone } else { stone2 };
                frame[hbottom][x] = Cell { ch: '▄', fg: col, bg: stone2 };
            }
        }

        // ── Embers (drawn over fire) ─────────────────────────────────────
        for e in &self.embers {
            let ex = e.x as usize;
            let ey = e.y as usize;
            if ey < h && ex < w {
                let ember_cell = Self::heat_to_cell(e.heat);
                let ch = if e.heat > 140 { '✦' } else if e.heat > 80 { '·' } else { '.' };
                frame[ey][ex] = Cell { ch, fg: ember_cell.fg, bg: frame[ey][ex].bg };
            }
        }

        frame
    }
}

