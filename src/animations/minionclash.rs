use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

#[derive(Clone)]
struct Minion {
    x: f64,
    y: usize,
    alive: bool,
    anim_frame: u64,
}

#[derive(Clone)]
struct Particle {
    x: f64,
    y: f64,
    ch: char,
    color: Color,
    life: u64,
}

#[derive(Clone, PartialEq)]
enum ClashPhase {
    Marching,
    Combat,
    Victory(bool), // true = blue won
    Reset,
}

pub struct MinionClash {
    blue_minions: Vec<Minion>,
    red_minions: Vec<Minion>,
    particles: Vec<Particle>,
    phase: ClashPhase,
    tick: u64,
    width: u16,
    height: u16,
    victory_timer: u64,
}

impl MinionClash {
    pub fn new() -> Self {
        MinionClash {
            blue_minions: vec![],
            red_minions: vec![],
            particles: vec![],
            phase: ClashPhase::Reset,
            tick: 0,
            width: 0,
            height: 0,
            victory_timer: 0,
        }
    }

    fn init(&mut self, w: u16, h: u16) {
        self.width = w;
        self.height = h;
        let num_lanes = 3usize;
        let center_y = h as usize / 2;
        let lane_spacing = (h as usize / (num_lanes + 1)).max(1);
        self.blue_minions = (0..num_lanes).flat_map(|lane| {
            let y = center_y - (num_lanes / 2) * lane_spacing + lane * lane_spacing;
            (0..5).map(move |i| Minion { x: i as f64 * 2.0, y: y.min(h as usize - 1), alive: true, anim_frame: 0 })
        }).collect();
        self.red_minions = (0..num_lanes).flat_map(|lane| {
            let y = center_y - (num_lanes / 2) * lane_spacing + lane * lane_spacing;
            let start = w as f64 - 1.0;
            (0..5).map(move |i| Minion { x: start - i as f64 * 2.0, y: y.min(h as usize - 1), alive: true, anim_frame: 0 })
        }).collect();
        self.particles = vec![];
        self.phase = ClashPhase::Marching;
        self.victory_timer = 0;
    }

    fn spawn_combat_particles(&mut self, x: f64, y: f64) {
        let mut rng = rand::thread_rng();
        let combat_chars = ['*', '✦', '×', '!', '★'];
        for _ in 0..3 {
            let ch = combat_chars[rng.gen_range(0..combat_chars.len())];
            let (r, g, b) = match rng.gen_range(0..3) {
                0 => (255u8, 255u8, 50u8),
                1 => (255u8, 100u8, 0u8),
                _ => (255u8, 255u8, 255u8),
            };
            self.particles.push(Particle {
                x: x + rng.gen_range(-2.0..2.0),
                y: y + rng.gen_range(-1.0..1.0),
                ch,
                color: Color::Rgb { r, g, b },
                life: rng.gen_range(5..15),
            });
        }
    }
}

impl Animation for MinionClash {
    fn name(&self) -> &'static str { "minionclash" }
    fn description(&self) -> &'static str { "⚔️  MOBA Minion Clash — blue vs red lane battle" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Lane wars!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        self.tick += 1;
        if self.width != width || self.height != height || self.phase == ClashPhase::Reset {
            self.init(width, height);
            return;
        }
        let mut rng = rand::thread_rng();
        let w = width as f64;
        let mid = w / 2.0;

        match &self.phase.clone() {
            ClashPhase::Marching => {
                // march toward center
                for m in &mut self.blue_minions {
                    if m.alive && m.x < mid {
                        m.x += 0.3;
                        m.anim_frame += 1;
                    }
                }
                for m in &mut self.red_minions {
                    if m.alive && m.x > mid {
                        m.x -= 0.3;
                        m.anim_frame += 1;
                    }
                }
                // check collision
                let blue_near: Vec<_> = self.blue_minions.iter().filter(|m| m.alive && m.x >= mid - 3.0).collect();
                let red_near: Vec<_> = self.red_minions.iter().filter(|m| m.alive && m.x <= mid + 3.0).collect();
                if !blue_near.is_empty() && !red_near.is_empty() {
                    self.phase = ClashPhase::Combat;
                }
            }
            ClashPhase::Combat => {
                // kill minions randomly
                if self.tick % 8 == 0 {
                    let blue_alive: Vec<usize> = self.blue_minions.iter().enumerate()
                        .filter(|(_, m)| m.alive).map(|(i, _)| i).collect();
                    let red_alive: Vec<usize> = self.red_minions.iter().enumerate()
                        .filter(|(_, m)| m.alive).map(|(i, _)| i).collect();
                    if !blue_alive.is_empty() && !red_alive.is_empty() {
                        if rng.gen_bool(0.5) {
                            let i = blue_alive[rng.gen_range(0..blue_alive.len())];
                            self.blue_minions[i].alive = false;
                            let (bx, by) = (self.blue_minions[i].x, self.blue_minions[i].y as f64);
                            self.spawn_combat_particles(bx, by);
                        } else {
                            let i = red_alive[rng.gen_range(0..red_alive.len())];
                            self.red_minions[i].alive = false;
                            let (bx, by) = (self.red_minions[i].x, self.red_minions[i].y as f64);
                            self.spawn_combat_particles(bx, by);
                        }
                    }
                    // spawn some particles at mid
                    self.spawn_combat_particles(mid + rng.gen_range(-2.0..2.0), height as f64 / 2.0);
                }
                let blue_alive = self.blue_minions.iter().filter(|m| m.alive).count();
                let red_alive = self.red_minions.iter().filter(|m| m.alive).count();
                if blue_alive == 0 {
                    self.phase = ClashPhase::Victory(false);
                    self.victory_timer = 0;
                } else if red_alive == 0 {
                    self.phase = ClashPhase::Victory(true);
                    self.victory_timer = 0;
                }
            }
            ClashPhase::Victory(_) => {
                self.victory_timer += 1;
                if self.victory_timer > 80 {
                    self.phase = ClashPhase::Reset;
                }
            }
            ClashPhase::Reset => {}
        }
        // decay particles
        self.particles.retain_mut(|p| {
            p.life = p.life.saturating_sub(1);
            p.life > 0
        });
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;

        for row in frame.iter_mut() {
            for cell in row.iter_mut() {
                *cell = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        }

        let put = |frame: &mut Frame, x: usize, y: usize, ch: char, fg: Color| {
            if x < w && y < h {
                frame[y][x] = Cell { ch, fg, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        };

        // draw lane lines
        for lane_y in [h / 4, h / 2, 3 * h / 4] {
            for x in 0..w {
                put(&mut frame, x, lane_y, '─', Color::Rgb { r: 40, g: 40, b: 80 });
            }
        }
        // mid line
        for y in 0..h {
            put(&mut frame, w / 2, y, '│', Color::Rgb { r: 60, g: 60, b: 60 });
        }

        // draw blue minions: ≡> 
        for m in &self.blue_minions {
            if !m.alive { continue; }
            let x = m.x as usize;
            let y = m.y;
            let ch = if (m.anim_frame / 4) % 2 == 0 { '>' } else { '»' };
            put(&mut frame, x, y, '≡', Color::Rgb { r: 50, g: 100, b: 255 });
            if x + 1 < w { put(&mut frame, x + 1, y, ch, Color::Rgb { r: 100, g: 180, b: 255 }); }
        }
        // draw red minions: <≡
        for m in &self.red_minions {
            if !m.alive { continue; }
            let x = m.x as usize;
            let y = m.y;
            let ch = if (m.anim_frame / 4) % 2 == 0 { '<' } else { '«' };
            put(&mut frame, x, y, ch, Color::Rgb { r: 255, g: 80, b: 80 });
            if x + 1 < w { put(&mut frame, x + 1, y, '≡', Color::Rgb { r: 220, g: 50, b: 50 }); }
        }

        // particles
        for p in &self.particles {
            let x = p.x as usize;
            let y = p.y as usize;
            if x < w && y < h {
                frame[y][x] = Cell { ch: p.ch, fg: p.color, bg: Color::Rgb { r: 0, g: 0, b: 5 } };
            }
        }

        // victory banner
        if let ClashPhase::Victory(blue) = &self.phase {
            let msg = if *blue { "⚡ BLUE WINS! ⚡" } else { "🔥 RED WINS! 🔥" };
            let fg = if *blue { Color::Rgb { r: 100, g: 150, b: 255 } } else { Color::Rgb { r: 255, g: 80, b: 80 } };
            let x = w.saturating_sub(msg.len()) / 2;
            let y = h / 2;
            for (i, ch) in msg.chars().enumerate() {
                put(&mut frame, x + i, y, ch, fg);
            }
        }

        frame
    }
}
