use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Note {
    x: f64, y: f64, vx: f64, vy: f64,
    ch: char, color: Color, life: u8,
}

pub struct Rave {
    phase: u64,
    eq_bars: Vec<f64>,
    eq_vel: Vec<f64>,
    notes: Vec<Note>,
}

fn hsv(h: f64, s: f64, v: f64) -> Color {
    let h = h % 360.0;
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;
    let (r, g, b) = if h < 60.0 { (c, x, 0.0) } else if h < 120.0 { (x, c, 0.0) }
        else if h < 180.0 { (0.0, c, x) } else if h < 240.0 { (0.0, x, c) }
        else if h < 300.0 { (x, 0.0, c) } else { (c, 0.0, x) };
    Color::Rgb { r: ((r + m) * 255.0) as u8, g: ((g + m) * 255.0) as u8, b: ((b + m) * 255.0) as u8 }
}

fn put(frame: &mut Frame, row: usize, col: usize, ch: char, fg: Color, bg: Color, w: usize, h: usize) {
    if row < h && col < w { frame[row][col] = Cell { ch, fg, bg }; }
}

impl Rave {
    pub fn new() -> Self {
        let eq_count = 40;
        let mut rng = rand::thread_rng();
        Rave {
            phase: 0,
            eq_bars: (0..eq_count).map(|_| rng.gen_range(0.1..0.7)).collect(),
            eq_vel: vec![0.0; eq_count],
            notes: Vec::new(),
        }
    }
}

impl Animation for Rave {
    fn name(&self) -> &'static str { "rave" }
    fn description(&self) -> &'static str { "🎶 Rave — DJ concert with headbanging crowd" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Feel the bass!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let mut rng = rand::thread_rng();
        self.phase += 1;

        let beat = self.phase % 8 == 0;
        let bass_beat = self.phase % 16 == 0;
        let eq_count = self.eq_bars.len();

        for i in 0..eq_count {
            if beat {
                let boost = if i < eq_count / 4 {
                    if bass_beat { rng.gen_range(0.5..1.0) } else { rng.gen_range(0.2..0.6) }
                } else if i < eq_count / 2 {
                    rng.gen_range(0.0..0.4)
                } else {
                    rng.gen_range(-0.05..0.3)
                };
                self.eq_vel[i] += boost;
            }
            self.eq_bars[i] += self.eq_vel[i];
            self.eq_vel[i] += rng.gen_range(-0.06..0.06);
            self.eq_vel[i] *= 0.88;
            self.eq_bars[i] = self.eq_bars[i].clamp(0.02, 1.0);
        }

        // Spawn floating music notes from the DJ booth area
        if self.phase % 10 == 0 {
            let cx = width as f64 / 2.0;
            let booth_y = height as f64 * 0.35;
            let note_chars = ['♪', '♫', '♬', '♩'];
            for _ in 0..rng.gen_range(1usize..3usize) {
                self.notes.push(Note {
                    x: cx + rng.gen_range(-8.0..8.0),
                    y: booth_y,
                    vx: rng.gen_range(-0.5..0.5),
                    vy: rng.gen_range(-0.45..-0.1),
                    ch: note_chars[rng.gen_range(0..4)],
                    color: hsv(rng.gen_range(0.0..360.0), 1.0, 1.0),
                    life: rng.gen_range(20u8..60u8),
                });
            }
        }
        for n in self.notes.iter_mut() {
            n.x += n.vx; n.y += n.vy;
            if n.life > 0 { n.life -= 1; }
        }
        self.notes.retain(|n| n.life > 0);
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;

        // ── Background: deep dark gradient ──────────────────────────────
        for y in 0..h {
            for x in 0..w {
                let t = y as f64 / h as f64;
                frame[y][x].bg = Color::Rgb { r: (4.0 + t * 10.0) as u8, g: 0, b: (12.0 + t * 18.0) as u8 };
            }
        }

        // ── Ceiling strip ───────────────────────────────────────────────
        for x in 0..w {
            frame[0][x] = Cell { ch: '▄', fg: Color::Rgb { r: 35, g: 25, b: 50 }, bg: Color::Rgb { r: 12, g: 8, b: 20 } };
        }

        // ── Colored stage lights on ceiling ─────────────────────────────
        let num_lights = (w / 8 + 1).max(4).min(14);
        let beam_rows = ((h as f64 * 0.22) as usize).clamp(2, 7);

        let lights: Vec<(usize, f64)> = (0..num_lights).map(|i| {
            let lx = i * w / num_lights + w / (num_lights * 2);
            let hue = (i as f64 / num_lights as f64 * 360.0 + self.phase as f64 * 1.8) % 360.0;
            (lx, hue)
        }).collect();

        for &(lx, hue) in &lights {
            if lx < w {
                let c = hsv(hue, 1.0, 1.0);
                frame[0][lx] = Cell { ch: '●', fg: c, bg: Color::Rgb { r: 12, g: 8, b: 20 } };
                // subtle glow neighbours
                if lx > 0 { let fc = &mut frame[0][lx - 1].fg; *fc = hsv(hue, 0.6, 0.6); }
                if lx + 1 < w { let fc = &mut frame[0][lx + 1].fg; *fc = hsv(hue, 0.6, 0.6); }
            }
        }

        // ── Sweeping light beams ─────────────────────────────────────────
        for row in 1..beam_rows {
            for &(lx, hue) in &lights {
                let swing = ((self.phase as f64 * 0.045 + lx as f64 * 0.28).sin()
                    * 4.0 * row as f64 / beam_rows as f64) as i32;
                let bx = lx as i32 + swing;
                if bx >= 0 && (bx as usize) < w {
                    let fade = 1.0 - row as f64 / beam_rows as f64;
                    let color = hsv(hue, 1.0, (fade * 0.75).max(0.08));
                    let cell = &mut frame[row][bx as usize];
                    if cell.ch == ' ' {
                        *cell = Cell { ch: '│', fg: color, bg: cell.bg };
                    }
                }
            }
        }

        // ── DJ Section ──────────────────────────────────────────────────
        let dj_cx = w / 2;
        let booth_w = (w / 3).max(16).min(32);
        let booth_left = dj_cx.saturating_sub(booth_w / 2);
        let booth_top = beam_rows + 2;
        let gold = Color::Rgb { r: 210, g: 180, b: 80 };
        let booth_bg = Color::Rgb { r: 15, g: 10, b: 5 };

        // DJ figure sits above booth
        let dj_row = booth_top.saturating_sub(3);
        if dj_row < h {
            let skin = Color::Rgb { r: 255, g: 210, b: 140 };
            let gray = Color::Rgb { r: 140, g: 140, b: 140 };
            let bg = frame[dj_row][dj_cx.min(w - 1)].bg;
            // headphones + head
            if dj_cx > 0 && dj_cx < w {
                if dj_cx - 1 < w { put(&mut frame, dj_row, dj_cx - 1, '(', gray, bg, w, h); }
                put(&mut frame, dj_row, dj_cx, '◉', skin, bg, w, h);
                if dj_cx + 1 < w { put(&mut frame, dj_row, dj_cx + 1, ')', gray, bg, w, h); }
            }
        }
        if dj_row + 1 < h {
            let r = dj_row + 1;
            let white = Color::Rgb { r: 220, g: 220, b: 220 };
            let bg = frame[r][dj_cx.min(w - 1)].bg;
            let arm_frame = (self.phase / 8) % 2;
            let (la, ra) = if arm_frame == 0 { ('/', '\\') } else { ('\\', '/') };
            if dj_cx > 0 { put(&mut frame, r, dj_cx - 1, la, white, bg, w, h); }
            put(&mut frame, r, dj_cx, '|', white, bg, w, h);
            if dj_cx + 1 < w { put(&mut frame, r, dj_cx + 1, ra, white, bg, w, h); }
        }

        // "DJ" label
        if dj_row + 2 < h && booth_top > 2 {
            let label = "DJ";
            let lx = dj_cx.saturating_sub(label.len() / 2);
            for (i, ch) in label.chars().enumerate() {
                let hue = (self.phase as f64 * 5.0 + i as f64 * 30.0) % 360.0;
                let bg = if dj_row + 2 < h && lx + i < w { frame[dj_row + 2][lx + i].bg } else { Color::Black };
                put(&mut frame, dj_row + 2, lx + i, ch, hsv(hue, 1.0, 1.0), bg, w, h);
            }
        }

        // Booth top border
        if booth_top < h {
            for xi in 0..booth_w {
                let x = booth_left + xi;
                if x >= w { continue; }
                let ch = if xi == 0 { '╔' } else if xi == booth_w - 1 { '╗' } else { '═' };
                frame[booth_top][x] = Cell { ch, fg: gold, bg: booth_bg };
            }
        }

        // Booth side borders + fill
        for row_off in 1..=2usize {
            let row = booth_top + row_off;
            if row >= h { continue; }
            if booth_left < w { frame[row][booth_left] = Cell { ch: '║', fg: gold, bg: booth_bg }; }
            let right = booth_left + booth_w - 1;
            if right < w { frame[row][right] = Cell { ch: '║', fg: gold, bg: booth_bg }; }
            for x in (booth_left + 1)..right.min(w) { frame[row][x].bg = booth_bg; }
        }

        // Turntables + mixer in booth row 1
        let cr1 = booth_top + 1;
        if cr1 < h {
            let spin_chars = ['◯', '○', '◎', '●'];
            let sl = spin_chars[(self.phase / 4) as usize % 4];
            let sr = spin_chars[(self.phase / 4 + 2) as usize % 4];
            let deck_l = booth_left + 2;
            let deck_r = booth_left + booth_w.saturating_sub(4);
            if deck_l + 2 < w {
                frame[cr1][deck_l]     = Cell { ch: '[', fg: Color::Rgb { r: 160, g: 160, b: 160 }, bg: booth_bg };
                frame[cr1][deck_l + 1] = Cell { ch: sl,  fg: Color::Rgb { r: 80, g: 200, b: 255 }, bg: booth_bg };
                frame[cr1][deck_l + 2] = Cell { ch: ']', fg: Color::Rgb { r: 160, g: 160, b: 160 }, bg: booth_bg };
            }
            if dj_cx < w { frame[cr1][dj_cx] = Cell { ch: '◆', fg: Color::Rgb { r: 255, g: 80, b: 80 }, bg: booth_bg }; }
            if deck_r + 2 < w {
                frame[cr1][deck_r]     = Cell { ch: '[', fg: Color::Rgb { r: 160, g: 160, b: 160 }, bg: booth_bg };
                frame[cr1][deck_r + 1] = Cell { ch: sr,  fg: Color::Rgb { r: 255, g: 150, b: 50 }, bg: booth_bg };
                frame[cr1][deck_r + 2] = Cell { ch: ']', fg: Color::Rgb { r: 160, g: 160, b: 160 }, bg: booth_bg };
            }
        }

        // VU meter waveform in booth row 2
        let cr2 = booth_top + 2;
        if cr2 < h {
            let inner_w = booth_w.saturating_sub(2);
            let vu_chars = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
            for xi in 0..inner_w {
                let x = booth_left + 1 + xi;
                if x >= w { continue; }
                let t = ((xi as f64 / inner_w as f64) * std::f64::consts::PI * 3.0 + self.phase as f64 * 0.28).sin() * 0.5 + 0.5;
                let idx = ((t * 7.0) as usize).min(7);
                let hue = (xi as f64 / inner_w as f64 * 120.0 + 80.0 + self.phase as f64 * 5.0) % 360.0;
                frame[cr2][x] = Cell { ch: vu_chars[idx], fg: hsv(hue, 1.0, 1.0), bg: booth_bg };
            }
        }

        // Booth bottom border
        let booth_bottom = booth_top + 3;
        if booth_bottom < h {
            for xi in 0..booth_w {
                let x = booth_left + xi;
                if x >= w { continue; }
                let ch = if xi == 0 { '╚' } else if xi == booth_w - 1 { '╝' } else { '═' };
                frame[booth_bottom][x] = Cell { ch, fg: gold, bg: booth_bg };
            }
        }

        // ── Crowd (two rows of headbanging people) ───────────────────────
        let person_spacing = 5usize;
        let num_people = w / person_spacing;
        let crowd_y_positions = [
            ((h as f64 * 0.54) as usize),
            ((h as f64 * 0.70) as usize),
        ];

        for (row_num, &crowd_y) in crowd_y_positions.iter().enumerate() {
            if crowd_y + 2 >= h { continue; }
            for pi in 0..num_people {
                let base_x = pi * person_spacing;
                // Staggered headbang phase per person and row
                let person_phase = (self.phase + pi as u64 * 3 + row_num as u64 * 11) / 5;
                let hb = person_phase % 3;
                let hue = (pi as f64 / num_people as f64 * 300.0 + self.phase as f64 * 2.0 + row_num as f64 * 120.0) % 360.0;
                let pc = hsv(hue, 0.85, 1.0);
                let cx = base_x + 2;

                // Head row: frame 0 = \o/, frame 1 = _o_, frame 2 = /o\
                let (la, ra) = match hb {
                    0 => ('\\', '/'),
                    1 => ('_', '_'),
                    _ => ('/', '\\'),
                };
                let bg0 = if crowd_y < h && cx < w { frame[crowd_y][cx].bg } else { Color::Rgb { r: 4, g: 0, b: 12 } };
                if cx > 0 && cx - 1 < w { frame[crowd_y][cx - 1] = Cell { ch: la, fg: pc, bg: bg0 }; }
                if cx < w { frame[crowd_y][cx] = Cell { ch: 'o', fg: pc, bg: bg0 }; }
                if cx + 1 < w { frame[crowd_y][cx + 1] = Cell { ch: ra, fg: pc, bg: bg0 }; }

                // Body row
                if crowd_y + 1 < h && cx < w {
                    let bg1 = frame[crowd_y + 1][cx].bg;
                    frame[crowd_y + 1][cx] = Cell { ch: '|', fg: pc, bg: bg1 };
                }

                // Feet row
                if crowd_y + 2 < h {
                    let bg2l = if cx > 0 && cx - 1 < w { frame[crowd_y + 2][cx - 1].bg } else { Color::Rgb { r: 4, g: 0, b: 12 } };
                    let bg2r = if cx + 1 < w { frame[crowd_y + 2][cx + 1].bg } else { Color::Rgb { r: 4, g: 0, b: 12 } };
                    if cx > 0 && cx - 1 < w { frame[crowd_y + 2][cx - 1] = Cell { ch: '/', fg: pc, bg: bg2l }; }
                    if cx + 1 < w { frame[crowd_y + 2][cx + 1] = Cell { ch: '\\', fg: pc, bg: bg2r }; }
                }
            }
        }

        // ── Equalizer bars at the bottom ─────────────────────────────────
        let eq_height = (h / 6).clamp(2, 5);
        let floor_row = h.saturating_sub(eq_height + 1);
        if floor_row < h {
            for x in 0..w {
                let bg = frame[floor_row][x].bg;
                frame[floor_row][x] = Cell { ch: '─', fg: Color::Rgb { r: 60, g: 55, b: 80 }, bg };
            }
        }
        let eq_count = self.eq_bars.len();
        for x in 0..w {
            let bar_idx = (x * eq_count / w.max(1)).min(eq_count - 1);
            let bar_h = (self.eq_bars[bar_idx] * eq_height as f64) as usize;
            let hue = (x as f64 / w as f64 * 200.0 + 160.0 + self.phase as f64 * 3.5) % 360.0;
            let color = hsv(hue, 1.0, 1.0);
            for dy in 0..bar_h {
                let row = h - 1 - dy;
                if row > floor_row {
                    let bg = frame[row][x].bg;
                    frame[row][x] = Cell { ch: if dy == 0 { '▄' } else { '█' }, fg: color, bg };
                }
            }
        }

        // ── Floating music notes ─────────────────────────────────────────
        for n in &self.notes {
            let nx = n.x as i32; let ny = n.y as i32;
            if nx >= 0 && (nx as usize) < w && ny >= 0 && (ny as usize) < h {
                let bg = frame[ny as usize][nx as usize].bg;
                frame[ny as usize][nx as usize] = Cell { ch: n.ch, fg: n.color, bg };
            }
        }

        frame
    }
}
