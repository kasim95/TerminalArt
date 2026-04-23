use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct Pipe {
    x: usize,
    y: usize,
    dx: i32,
    dy: i32,
    color: Color,
    active: bool,
}

pub struct Pipes {
    pipes: Vec<Pipe>,
    grid: Vec<Vec<char>>,
    color_grid: Vec<Vec<Color>>,
    gw: usize,
    gh: usize,
    tick: u64,
    color_idx: usize,
}

const PIPE_COLORS: [Color; 7] = [Color::Red, Color::Green, Color::Yellow, Color::Blue, Color::Magenta, Color::Cyan, Color::White];

fn corner_char(_old_dx: i32, _old_dy: i32, _new_dx: i32, _new_dy: i32) -> char {
    '+'
}

impl Pipes {
    pub fn new() -> Self {
        Pipes { pipes: Vec::new(), grid: Vec::new(), color_grid: Vec::new(), gw: 0, gh: 0, tick: 0, color_idx: 0 }
    }

    fn init(&mut self, w: usize, h: usize) {
        self.gw = w; self.gh = h;
        self.grid = vec![vec![' '; w]; h];
        self.color_grid = vec![vec![Color::White; w]; h];
        self.pipes.clear(); self.tick = 0;
        for _ in 0..4 { self.spawn_pipe(w, h); }
    }

    fn spawn_pipe(&mut self, w: usize, h: usize) {
        let mut rng = rand::thread_rng();
        let dirs = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)];
        let (dx, dy) = dirs[rng.gen_range(0..4)];
        let x = rng.gen_range(1..w.saturating_sub(1));
        let y = rng.gen_range(1..h.saturating_sub(1));
        let color = PIPE_COLORS[self.color_idx % PIPE_COLORS.len()];
        self.color_idx = (self.color_idx + 1) % PIPE_COLORS.len();
        self.pipes.push(Pipe { x, y, dx, dy, color, active: true });
    }
}

impl Animation for Pipes {
    fn name(&self) -> &'static str { "pipes" }
    fn description(&self) -> &'static str { "Pipes - classic screensaver pipes growing across the terminal" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Nostalgia intensifies." }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let w = width as usize; let h = height as usize;
        if self.gw != w || self.gh != h || self.gw == 0 { self.init(w, h); }
        self.tick += 1;
        if self.tick % 300 == 0 {
            self.grid = vec![vec![' '; w]; h];
            self.color_grid = vec![vec![Color::White; w]; h];
            self.pipes.clear();
            for _ in 0..4 { self.spawn_pipe(w, h); }
        }
        let mut rng = rand::thread_rng();
        let mut deactivated = 0usize;
        for pipe in self.pipes.iter_mut() {
            if !pipe.active { continue; }
            if rng.gen_bool(0.15) {
                let perp: [(i32,i32); 2] = if pipe.dx != 0 { [(0,1),(0,-1)] } else { [(1,0),(-1,0)] };
                let (new_dx, new_dy) = perp[rng.gen_range(0..2)];
                let corner = corner_char(pipe.dx, pipe.dy, new_dx, new_dy);
                if pipe.y < h && pipe.x < w { self.grid[pipe.y][pipe.x] = corner; self.color_grid[pipe.y][pipe.x] = pipe.color; }
                pipe.dx = new_dx; pipe.dy = new_dy;
            }
            let new_x = pipe.x as i32 + pipe.dx;
            let new_y = pipe.y as i32 + pipe.dy;
            if new_x < 0 || new_x >= w as i32 || new_y < 0 || new_y >= h as i32 || self.grid[new_y as usize][new_x as usize] != ' ' {
                pipe.active = false; deactivated += 1; continue;
            }
            let (nx, ny) = (new_x as usize, new_y as usize);
            let ch = if pipe.dx != 0 { '-' } else { '|' };
            self.grid[ny][nx] = ch; self.color_grid[ny][nx] = pipe.color;
            pipe.x = nx; pipe.y = ny;
        }
        let active = self.pipes.iter().filter(|p| p.active).count();
        if active < 6 && rng.gen_bool(0.2) { self.spawn_pipe(w, h); }
        for _ in 0..deactivated.min(2) { if rng.gen_bool(0.5) { self.spawn_pipe(w, h); } }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;
        for y in 0..h { for x in 0..w { frame[y][x].bg = Color::Rgb { r: 0, g: 0, b: 0 }; } }
        for y in 0..h.min(self.gh) {
            for x in 0..w.min(self.gw) {
                let ch = self.grid[y][x];
                if ch != ' ' { frame[y][x] = Cell { ch, fg: self.color_grid[y][x], bg: Color::Rgb { r: 0, g: 0, b: 0 } }; }
            }
        }
        frame
    }
}
