use std::collections::VecDeque;
use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct SnakeGame {
    body: VecDeque<(usize, usize)>,
    dir: (i32, i32),
    apple: (usize, usize),
    score: u32,
    growing: u8,
    reset_timer: u8,
    gw: usize,
    gh: usize,
    pos_history: VecDeque<(usize, usize)>,
    stuck_timer: u32,
    random_escape_remaining: u32,
}

pub struct Snake {
    game: SnakeGame,
    tick: u64,
}

impl Snake {
    pub fn new() -> Self {
        Snake {
            game: SnakeGame { body: VecDeque::new(), dir: (1, 0), apple: (10, 10), score: 0, growing: 0, reset_timer: 0, gw: 0, gh: 0, pos_history: VecDeque::new(), stuck_timer: 0, random_escape_remaining: 0 },
            tick: 0,
        }
    }

    fn place_apple(body: &VecDeque<(usize, usize)>, gw: usize, gh: usize) -> (usize, usize) {
        let mut rng = rand::thread_rng();
        for _ in 0..1000 {
            let x = rng.gen_range(1..gw.saturating_sub(1));
            let y = rng.gen_range(2..gh.saturating_sub(2));
            if !body.contains(&(x, y)) { return (x, y); }
        }
        (gw / 3, gh / 3)
    }

    fn init_game(&mut self, w: usize, h: usize) {
        self.game.gw = w; self.game.gh = h;
        let cx = w / 2; let cy = h / 2;
        self.game.body.clear();
        for i in 0..5 { self.game.body.push_back((cx.saturating_sub(i), cy)); }
        self.game.dir = (1, 0);
        self.game.apple = Self::place_apple(&self.game.body, w, h);
        self.game.score = 0; self.game.growing = 0; self.game.reset_timer = 0;
        self.game.pos_history.clear(); self.game.stuck_timer = 0; self.game.random_escape_remaining = 0;
    }
}

impl Animation for Snake {
    fn name(&self) -> &'static str { "snake" }
    fn description(&self) -> &'static str { "Snake - autonomous snake hunting apples" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. The snake knows where to go." }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let w = width as usize; let h = height as usize;
        if self.game.gw != w || self.game.gh != h { self.init_game(w, h); }
        self.tick += 1;
        if self.game.reset_timer > 0 {
            self.game.reset_timer -= 1;
            if self.game.reset_timer == 0 { self.init_game(w, h); }
            return;
        }
        let gw = self.game.gw; let gh = self.game.gh;
        let apple = self.game.apple;
        let head = self.game.body.front().copied().unwrap_or((gw / 2, gh / 2));
        let body_len = self.game.body.len();
        let cur_dir = self.game.dir;
        let reverse = (-cur_dir.0, -cur_dir.1);
        let dirs = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)];
        let mut best_score = i32::MIN;
        let mut best_dir = cur_dir;
        let mut found = false;
        let mut valid_dirs: Vec<(i32, i32)> = Vec::new();
        let mut rng = rand::thread_rng();
        for &(dx, dy) in &dirs {
            if (dx, dy) == reverse { continue; }
            let nx = head.0 as i32 + dx; let ny = head.1 as i32 + dy;
            if nx < 1 || nx >= gw as i32 - 1 || ny < 2 || ny >= gh as i32 - 3 { continue; }
            let nx = nx as usize; let ny = ny as usize;
            let collides = self.game.body.iter().take(body_len.saturating_sub(1)).any(|&(bx, by)| bx == nx && by == ny);
            if collides { continue; }
            valid_dirs.push((dx, dy));
            let score = -((nx as i32 - apple.0 as i32).abs() + (ny as i32 - apple.1 as i32).abs());
            if score > best_score { best_score = score; best_dir = (dx, dy); found = true; }
        }

        // Detect repeating cycles in head positions (2-cycle, 3-cycle, or 4-cycle)
        let ph = &self.game.pos_history;
        let in_loop =
            (ph.len() >= 4 && ph[0] == ph[2] && ph[1] == ph[3]) ||         // 2-cycle A-B-A-B
            (ph.len() >= 6 && ph[0] == ph[3] && ph[1] == ph[4]) ||         // 3-cycle
            (ph.len() >= 8 && ph[0] == ph[4] && ph[1] == ph[5]);           // 4-cycle
        if in_loop {
            self.game.stuck_timer = self.game.stuck_timer.saturating_add(1);
        } else {
            self.game.stuck_timer = self.game.stuck_timer.saturating_sub(1);
        }

        // Threshold = 1: break out as soon as a cycle is confirmed
        if self.game.stuck_timer >= 1 && !valid_dirs.is_empty() && rng.gen_bool(0.82) {
            best_dir = valid_dirs[rng.gen_range(0..valid_dirs.len())];
            found = true;
            self.game.stuck_timer = 0;
            self.game.random_escape_remaining = 8;  // keep injecting randomness for 8 more moves
            self.game.pos_history.clear();
        } else if self.game.random_escape_remaining > 0 && !valid_dirs.is_empty() {
            // Continue with partial randomness to fully break out of the stuck region
            if rng.gen_bool(0.38) {
                best_dir = valid_dirs[rng.gen_range(0..valid_dirs.len())];
                found = true;
            }
            self.game.random_escape_remaining -= 1;
        }

        if !found {
            let nx = head.0 as i32 + reverse.0; let ny = head.1 as i32 + reverse.1;
            if nx >= 0 && nx < gw as i32 && ny >= 0 && ny < gh as i32 { best_dir = reverse; }
        }
        self.game.dir = best_dir;
        let new_head = ((head.0 as i32 + best_dir.0) as usize, (head.1 as i32 + best_dir.1) as usize);
        if new_head.0 < 1 || new_head.0 >= gw.saturating_sub(1) || new_head.1 < 2 || new_head.1 >= gh.saturating_sub(2) {
            self.game.reset_timer = 30; return;
        }
        let self_coll = self.game.body.iter().take(body_len.saturating_sub(1)).any(|&(bx, by)| bx == new_head.0 && by == new_head.1);
        if self_coll { self.game.reset_timer = 30; return; }

        // Track position history for loop detection (keep last 16)
        self.game.pos_history.push_front(new_head);
        if self.game.pos_history.len() > 16 { self.game.pos_history.pop_back(); }

        if new_head == apple {
            self.game.growing += 3; self.game.score += 1;
            self.game.apple = Self::place_apple(&self.game.body, gw, gh);
            self.game.stuck_timer = 0;
            self.game.random_escape_remaining = 0;
            self.game.pos_history.clear();
        }
        self.game.body.push_front(new_head);
        if self.game.growing > 0 { self.game.growing -= 1; } else { self.game.body.pop_back(); }
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize; let h = height as usize;
        for y in 0..h { for x in 0..w { frame[y][x].bg = if (x + y) % 2 == 0 { Color::Rgb { r: 0, g: 40, b: 0 } } else { Color::Rgb { r: 0, g: 30, b: 0 } }; } }
        for x in 0..w {
            let c = Cell { ch: '\u{2588}', fg: Color::Rgb { r: 0, g: 100, b: 0 }, bg: Color::Rgb { r: 0, g: 40, b: 0 } };
            frame[0][x] = c.clone();
            if h > 1 { frame[h - 1][x] = c; }
        }
        for y in 0..h {
            let c = Cell { ch: '\u{2588}', fg: Color::Rgb { r: 0, g: 100, b: 0 }, bg: Color::Rgb { r: 0, g: 40, b: 0 } };
            frame[y][0] = c.clone();
            if w > 1 { frame[y][w - 1] = c; }
        }
        let (ax, ay) = self.game.apple;
        if ay < h && ax < w { frame[ay][ax] = Cell { ch: '@', fg: Color::Red, bg: frame[ay][ax].bg }; }
        let body_len = self.game.body.len();
        for (i, &(bx, by)) in self.game.body.iter().enumerate() {
            if by >= h || bx >= w { continue; }
            let (ch, fg) = if i == 0 { ('\u{2588}', Color::Green) }
                else if i >= body_len.saturating_sub(2) { ('\u{2591}', Color::Rgb { r: 0, g: 120, b: 0 }) }
                else { ('\u{2593}', Color::Rgb { r: 0, g: 180, b: 0 }) };
            let bg = frame[by][bx].bg;
            frame[by][bx] = Cell { ch, fg, bg };
        }
        let score_str = format!("SCORE: {}", self.game.score);
        let sx = (w / 2).saturating_sub(score_str.len() / 2);
        for (i, ch) in score_str.chars().enumerate() {
            if sx + i < w { frame[1][sx + i] = Cell { ch, fg: Color::White, bg: Color::Rgb { r: 0, g: 0, b: 0 } }; }
        }
        if self.game.reset_timer > 0 {
            let msg = "GAME OVER";
            let mx = (w / 2).saturating_sub(msg.len() / 2); let my = h / 2;
            for (i, ch) in msg.chars().enumerate() {
                if mx + i < w && my < h { frame[my][mx + i] = Cell { ch, fg: Color::White, bg: Color::Rgb { r: 100, g: 0, b: 0 } }; }
            }
        }
        frame
    }
}
