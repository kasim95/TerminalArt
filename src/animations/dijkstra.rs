use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

#[derive(Clone, PartialEq)]
pub enum DijkPhase {
    Searching,
    PathFound,
    Reset,
}

pub struct Dijkstra {
    dist: Vec<Vec<u32>>,
    visited: Vec<Vec<bool>>,
    path: Vec<(usize, usize)>,
    frontier: Vec<(usize, usize)>,
    phase: DijkPhase,
    tick: u64,
    src: (usize, usize),
    dst: (usize, usize),
    walls: Vec<Vec<bool>>,
    prev: Vec<Vec<Option<(usize, usize)>>>,
    gw: usize,
    gh: usize,
    path_timer: u64,
}

impl Dijkstra {
    pub fn new() -> Self {
        Dijkstra {
            dist: vec![],
            visited: vec![],
            path: vec![],
            frontier: vec![],
            phase: DijkPhase::Reset,
            tick: 0,
            src: (1, 1),
            dst: (10, 10),
            walls: vec![],
            prev: vec![],
            gw: 0,
            gh: 0,
            path_timer: 0,
        }
    }

    fn init(&mut self, w: usize, h: usize) {
        let mut rng = rand::thread_rng();
        self.gw = w;
        self.gh = h;
        self.walls = vec![vec![false; w]; h];
        // random walls (~20%)
        for y in 0..h {
            for x in 0..w {
                self.walls[y][x] = rng.gen_bool(0.2);
            }
        }
        self.src = (rng.gen_range(0..w / 2), rng.gen_range(0..h / 2));
        self.dst = (rng.gen_range(w / 2..w), rng.gen_range(h / 2..h));
        self.walls[self.src.1][self.src.0] = false;
        self.walls[self.dst.1][self.dst.0] = false;
        self.dist = vec![vec![u32::MAX; w]; h];
        self.visited = vec![vec![false; w]; h];
        self.prev = vec![vec![None; w]; h];
        self.path = vec![];
        self.frontier = vec![self.src];
        self.dist[self.src.1][self.src.0] = 0;
        self.phase = DijkPhase::Searching;
        self.path_timer = 0;
    }

    fn step_search(&mut self) {
        if self.frontier.is_empty() {
            self.phase = DijkPhase::PathFound;
            self.trace_path();
            return;
        }
        // pick minimum dist from frontier
        let (idx, _) = self.frontier.iter().enumerate()
            .min_by_key(|(_, &(x, y))| self.dist[y][x])
            .map(|(i, &p)| (i, p))
            .unwrap();
        let (cx, cy) = self.frontier.remove(idx);
        if self.visited[cy][cx] { return; }
        self.visited[cy][cx] = true;
        if (cx, cy) == self.dst {
            self.phase = DijkPhase::PathFound;
            self.trace_path();
            return;
        }
        let d = self.dist[cy][cx];
        let neighbors = [(0i32, -1i32), (0, 1), (-1, 0), (1, 0)];
        for (dx, dy) in neighbors {
            let nx = cx as i32 + dx;
            let ny = cy as i32 + dy;
            if nx < 0 || ny < 0 || nx >= self.gw as i32 || ny >= self.gh as i32 { continue; }
            let nx = nx as usize; let ny = ny as usize;
            if self.walls[ny][nx] || self.visited[ny][nx] { continue; }
            let nd = d.saturating_add(1);
            if nd < self.dist[ny][nx] {
                self.dist[ny][nx] = nd;
                self.prev[ny][nx] = Some((cx, cy));
                self.frontier.push((nx, ny));
            }
        }
    }

    fn trace_path(&mut self) {
        self.path = vec![];
        let mut cur = self.dst;
        loop {
            self.path.push(cur);
            if cur == self.src { break; }
            match self.prev[cur.1][cur.0] {
                Some(p) => cur = p,
                None => break,
            }
            if self.path.len() > self.gw * self.gh { break; }
        }
    }
}

impl Animation for Dijkstra {
    fn name(&self) -> &'static str { "dijkstra" }
    fn description(&self) -> &'static str { "🗺️  Dijkstra's Pathfinding — wave expansion on a grid" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Watch the wave find the path!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let w = width as usize;
        let h = height as usize;
        self.tick += 1;
        if self.gw != w || self.gh != h || self.phase == DijkPhase::Reset {
            self.init(w, h);
            return;
        }
        match self.phase {
            DijkPhase::Searching => {
                for _ in 0..3 { self.step_search(); }
            }
            DijkPhase::PathFound => {
                self.path_timer += 1;
                if self.path_timer > 80 {
                    self.phase = DijkPhase::Reset;
                }
            }
            DijkPhase::Reset => {
                self.init(w, h);
            }
        }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;
        // fill background
        for row in frame.iter_mut() {
            for cell in row.iter_mut() {
                *cell = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 0, b: 15 } };
            }
        }
        if self.gw == 0 || self.gh == 0 { return frame; }
        // find max dist for color scaling
        let max_d = self.dist.iter().flat_map(|r| r.iter())
            .filter(|&&d| d != u32::MAX).max().copied().unwrap_or(1).max(1);

        for y in 0..h.min(self.gh) {
            for x in 0..w.min(self.gw) {
                let cell = if self.walls[y][x] {
                    Cell { ch: '#', fg: Color::Rgb { r: 80, g: 80, b: 80 }, bg: Color::Rgb { r: 10, g: 10, b: 10 } }
                } else if (x, y) == self.src {
                    Cell { ch: 'S', fg: Color::Rgb { r: 50, g: 255, b: 50 }, bg: Color::Rgb { r: 0, g: 0, b: 15 } }
                } else if (x, y) == self.dst {
                    Cell { ch: 'T', fg: Color::Rgb { r: 255, g: 50, b: 50 }, bg: Color::Rgb { r: 0, g: 0, b: 15 } }
                } else if self.visited[y][x] {
                    let d = self.dist[y][x];
                    let t = d as f64 / max_d as f64;
                    let r = (t * 200.0) as u8;
                    let b = ((1.0 - t) * 200.0) as u8;
                    Cell { ch: '·', fg: Color::Rgb { r, g: 50, b }, bg: Color::Rgb { r: 0, g: 0, b: 15 } }
                } else if self.frontier.contains(&(x, y)) {
                    let blink = (self.tick / 3) % 2 == 0;
                    let fg = if blink { Color::Rgb { r: 255, g: 255, b: 0 } } else { Color::Rgb { r: 180, g: 180, b: 0 } };
                    Cell { ch: '◆', fg, bg: Color::Rgb { r: 0, g: 0, b: 15 } }
                } else {
                    Cell { ch: '·', fg: Color::Rgb { r: 30, g: 30, b: 60 }, bg: Color::Rgb { r: 0, g: 0, b: 15 } }
                };
                frame[y][x] = cell;
            }
        }
        // Draw path on top
        for &(px, py) in &self.path {
            if px < w && py < h && (px, py) != self.src && (px, py) != self.dst {
                frame[py][px] = Cell { ch: '★', fg: Color::Rgb { r: 255, g: 255, b: 255 }, bg: Color::Rgb { r: 0, g: 0, b: 15 } };
            }
        }
        frame
    }
}
