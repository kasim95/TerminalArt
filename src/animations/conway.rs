use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

pub struct Conway {
    grid: Vec<Vec<bool>>,
    next: Vec<Vec<bool>>,
    age: Vec<Vec<u8>>,
    tick: u64,
    grid_w: usize,
    grid_h: usize,
}

impl Conway {
    pub fn new() -> Self {
        Conway {
            grid: vec![],
            next: vec![],
            age: vec![],
            tick: 0,
            grid_w: 0,
            grid_h: 0,
        }
    }

    fn init(&mut self, w: usize, h: usize) {
        let mut rng = rand::thread_rng();
        self.grid_w = w;
        self.grid_h = h;
        self.grid = (0..h).map(|_| (0..w).map(|_| rng.gen_bool(0.3)).collect()).collect();
        self.next = vec![vec![false; w]; h];
        self.age = vec![vec![0u8; w]; h];
    }

    fn randomize_fraction(&mut self, fraction: f64) {
        let mut rng = rand::thread_rng();
        let w = self.grid_w;
        let h = self.grid_h;
        for y in 0..h {
            for x in 0..w {
                if rng.gen_bool(fraction) {
                    self.grid[y][x] = rng.gen_bool(0.5);
                }
            }
        }
    }

    fn step(&mut self) {
        let w = self.grid_w;
        let h = self.grid_h;
        for y in 0..h {
            for x in 0..w {
                let mut live = 0u8;
                for dy in [-1i32, 0, 1] {
                    for dx in [-1i32, 0, 1] {
                        if dx == 0 && dy == 0 { continue; }
                        let ny = (y as i32 + dy).rem_euclid(h as i32) as usize;
                        let nx = (x as i32 + dx).rem_euclid(w as i32) as usize;
                        if self.grid[ny][nx] { live += 1; }
                    }
                }
                let alive = self.grid[y][x];
                self.next[y][x] = matches!((alive, live), (true, 2) | (true, 3) | (false, 3));
            }
        }
        for y in 0..h {
            for x in 0..w {
                self.grid[y][x] = self.next[y][x];
                if self.grid[y][x] {
                    self.age[y][x] = self.age[y][x].saturating_add(1);
                } else {
                    self.age[y][x] = 0;
                }
            }
        }
    }
}

impl Animation for Conway {
    fn name(&self) -> &'static str { "conway" }
    fn description(&self) -> &'static str { "🧬 Conway's Game of Life — cellular automaton" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Generations evolve automatically." }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let w = width as usize;
        let h = height as usize;
        if self.grid_w != w || self.grid_h != h {
            self.init(w, h);
            self.tick = 0;
        }
        if self.tick % 120 == 0 && self.tick > 0 {
            self.randomize_fraction(0.1);
        }
        self.step();
        self.tick += 1;
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;
        for y in 0..h.min(self.grid_h) {
            for x in 0..w.min(self.grid_w) {
                if self.grid[y][x] {
                    let age = self.age[y][x];
                    let fg = if age < 4 {
                        Color::Rgb { r: 100, g: 255, b: 100 }
                    } else if age < 12 {
                        Color::Rgb { r: 0, g: 200, b: 0 }
                    } else {
                        Color::Rgb { r: 0, g: 120, b: 0 }
                    };
                    frame[y][x] = Cell { ch: '█', fg, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
                } else {
                    frame[y][x] = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 0 } };
                }
            }
        }
        frame
    }
}
