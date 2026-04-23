use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Ember {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: u8,
    max_life: u8,
}

pub struct Aegis {
    embers: Vec<Ember>,
    frame: u64,
}

impl Aegis {
    pub fn new() -> Self { Aegis { embers: Vec::new(), frame: 0 } }
}

const SHIELD: [&str; 18] = [
    "        ╔═══════════════════╗        ",
    "      ╔═╣ ·  ·  ·  ·  ·  · ╠═╗      ",
    "    ╔═╝ ╚═══════════════════╝ ╚═╗    ",
    "   ╔╝   ║  ╔═════════════╗  ║   ╚╗   ",
    "   ║    ║  ║  ◈    ★   ◈  ║  ║    ║   ",
    "   ║    ║  ║  │ ╔══════╗ │  ║  ║    ║   ",
    "   ║    ║  ║  │ ║  ⊕   ║ │  ║  ║    ║   ",
    "   ║    ║  ║  │ ╚══════╝ │  ║  ║    ║   ",
    "   ║    ║  ║  ◈    ★   ◈  ║  ║    ║   ",
    "   ╚╗   ║  ╚═════════════╝  ║   ╔╝   ",
    "    ╚═╗ ╔═══════════════════╗ ╔═╝    ",
    "      ╚═╣ ·  ·  ·  ·  ·  · ╠═╝      ",
    "        ╚══╗             ╔══╝        ",
    "           ╚══╗       ╔══╝           ",
    "              ╚══╗ ╔══╝              ",
    "                 ╚═╝                 ",
    "                  ║                  ",
    "                  ▼                  ",
];

impl Animation for Aegis {
    fn name(&self) -> &'static str { "aegis" }
    fn description(&self) -> &'static str { "🛡️  Glowing Aegis — pulsing shield relic with embers" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Bask in its glow." }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let cx = (width / 2) as f64;
        let cy = (height / 2) as f64;
        let shield_bottom_y = cy + 9.0;
        let mut rng = rand::thread_rng();
        let count = rng.gen_range(2usize..=3);
        for _ in 0..count {
            let ex = cx + rng.gen_range(-4.0f64..4.0f64);
            let ey = shield_bottom_y + 1.0;
            let vx = rng.gen_range(-0.2f64..0.2f64);
            let vy = rng.gen_range(-0.8f64..-0.3f64);
            let max_life = rng.gen_range(20u8..60u8);
            self.embers.push(Ember { x: ex, y: ey, vx, vy, life: max_life, max_life });
        }
        for e in self.embers.iter_mut() {
            e.x += e.vx;
            e.y += e.vy;
            if e.life > 0 { e.life -= 1; }
            e.vx += rng.gen_range(-0.05f64..0.05f64);
        }
        self.embers.retain(|e| e.life > 0);
        self.frame += 1;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;
        let cx = w / 2; let cy = h / 2;
        for y in 0..h {
            for x in 0..w {
                let dx = x as f64 - cx as f64;
                let dy = y as f64 - cy as f64;
                let dist = (dx*dx + dy*dy).sqrt();
                let b = if dist < 20.0 { ((20.0 - dist).max(0.0) as u8).saturating_mul(2) } else { 0 };
                frame[y][x].bg = Color::Rgb { r: 0, g: 0, b: b };
            }
        }
        let pulse = (self.frame as f64 * 0.05).sin() * 0.5 + 0.5;
        let shield_start_y = cy as i32 - 9;
        for (i, line) in SHIELD.iter().enumerate() {
            let sy = shield_start_y + i as i32;
            if sy < 0 || sy >= h as i32 { continue; }
            let sy = sy as usize;
            let line_len = line.chars().count();
            let sx = cx as i32 - (line_len / 2) as i32;
            for (j, ch) in line.chars().enumerate() {
                if ch == ' ' { continue; }
                let sx_j = sx + j as i32;
                if sx_j < 0 || sx_j >= w as i32 { continue; }
                let sx_j = sx_j as usize;
                let dx = sx_j as f64 - cx as f64;
                let dy = sy as f64 - cy as f64;
                let dist = (dx*dx + dy*dy).sqrt();
                let fg = if dist < 3.0 { Color::White }
                    else if dist < 8.0 { Color::Rgb { r: (pulse * 100.0) as u8, g: (pulse * 200.0) as u8, b: 255 } }
                    else { Color::Rgb { r: 0, g: 50, b: 180 } };
                let bg = frame[sy][sx_j].bg;
                frame[sy][sx_j] = Cell { ch, fg, bg };
            }
        }
        for e in &self.embers {
            let ex = e.x as i32; let ey = e.y as i32;
            if ex < 0 || ex >= w as i32 || ey < 0 || ey >= h as i32 { continue; }
            let ex = ex as usize; let ey = ey as usize;
            let life_ratio = e.life as f64 / e.max_life as f64;
            let (ch, fg) = if life_ratio > 0.6 { ('*', Color::Rgb { r: 255, g: 200, b: 0 }) }
                else if life_ratio > 0.3 { ('.', Color::Rgb { r: 255, g: 100, b: 0 }) }
                else { (',', Color::Rgb { r: 180, g: 0, b: 0 }) };
            let bg = frame[ey][ex].bg;
            frame[ey][ex] = Cell { ch, fg, bg };
        }
        frame
    }
}
