use rand::Rng;
use crossterm::style::Color;
use super::{Animation, AnimationConfig, Cell, Frame, new_frame};

struct LogLine {
    text: String,
    color: Color,
    age: u64,
}

struct Particle {
    x: f64,
    y: f64,
    speed: f64,
    color: Color,
}

pub struct Logstash {
    input_lines: Vec<LogLine>,
    output_lines: Vec<LogLine>,
    particles: Vec<Particle>,
    tick: u64,
}

static INPUT_MSGS: &[(&str, (u8, u8, u8))] = &[
    ("2024-01-15 ERR kernel panic", (255, 80, 80)),
    ("WARN [app] connection timeout", (255, 200, 50)),
    ("INFO [nginx] GET /api/v1/users", (180, 180, 180)),
    ("DEBUG [db] query took 42ms", (120, 120, 120)),
    ("ERROR [auth] invalid token", (255, 60, 60)),
    ("2024-01-15 INFO startup complete", (150, 220, 150)),
    ("FATAL out of memory", (255, 0, 0)),
    ("WARN [net] packet loss 5%", (255, 180, 0)),
    ("INFO [cache] evicted 200 keys", (160, 160, 255)),
    ("DEBUG [worker] job queued", (130, 130, 130)),
];

static OUTPUT_MSGS: &[&str] = &[
    r#"{"level":"ERROR","msg":"kernel panic"}"#,
    r#"{"level":"WARN","msg":"connection timeout"}"#,
    r#"{"level":"INFO","path":"/api/v1/users"}"#,
    r#"{"level":"DEBUG","query_ms":42}"#,
    r#"{"level":"ERROR","msg":"invalid token"}"#,
    r#"{"level":"INFO","msg":"startup complete"}"#,
    r#"{"level":"FATAL","msg":"OOM"}"#,
    r#"{"level":"WARN","loss":"5%"}"#,
];

impl Logstash {
    pub fn new() -> Self {
        Logstash {
            input_lines: vec![],
            output_lines: vec![],
            particles: vec![],
            tick: 0,
        }
    }
}

impl Animation for Logstash {
    fn name(&self) -> &'static str { "logstash" }
    fn description(&self) -> &'static str { "📋 Logstash pipeline — logs flowing through a filter" }
    fn extra_help(&self) -> &'static str { "  No extra arguments. Watch logs transform!" }

    fn update(&mut self, _frame: u64, width: u16, height: u16, _config: &AnimationConfig) {
        if width == 0 || height == 0 { return; }
        let mut rng = rand::thread_rng();
        let w = width as usize;
        let h = height as usize;
        let left_w = (w * 30 / 100).max(10);
        let center_w = (w * 10 / 100).max(8);
        let right_w = (w * 30 / 100).max(10);
        let center_x = left_w as f64;
        let right_x = (left_w + center_w) as f64;
        self.tick += 1;

        // add input lines
        if self.tick % 6 == 0 {
            let idx = rng.gen_range(0..INPUT_MSGS.len());
            let (text, (r, g, b)) = INPUT_MSGS[idx];
            self.input_lines.push(LogLine {
                text: text.to_string(),
                color: Color::Rgb { r, g, b },
                age: 0,
            });
        }
        // add output lines
        if self.tick % 8 == 0 {
            let idx = rng.gen_range(0..OUTPUT_MSGS.len());
            self.output_lines.push(LogLine {
                text: OUTPUT_MSGS[idx].to_string(),
                color: Color::Rgb { r: 50, g: 220, b: 50 },
                age: 0,
            });
        }
        // spawn particles
        if self.tick % 4 == 0 {
            let py = rng.gen_range(1..h.saturating_sub(1)) as f64;
            self.particles.push(Particle {
                x: center_x + 1.0,
                y: py,
                speed: rng.gen_range(0.4..1.2),
                color: Color::Rgb { r: 255, g: rng.gen_range(100..255), b: 0 },
            });
        }
        // move particles
        self.particles.retain_mut(|p| {
            p.x += p.speed;
            p.x < right_x + right_w as f64
        });
        // age lines and trim
        for l in &mut self.input_lines { l.age += 1; }
        for l in &mut self.output_lines { l.age += 1; }
        let max_lines = h.saturating_sub(2);
        self.input_lines.retain(|l| l.age < (max_lines * 8) as u64);
        self.output_lines.retain(|l| l.age < (max_lines * 8) as u64);
        while self.input_lines.len() > max_lines { self.input_lines.remove(0); }
        while self.output_lines.len() > max_lines { self.output_lines.remove(0); }
        let _ = (center_w, right_x, right_w);
    }

    fn render(&self, width: u16, height: u16) -> Frame {
        let mut frame = new_frame(width, height);
        if width == 0 || height == 0 { return frame; }
        let w = width as usize;
        let h = height as usize;

        // background
        for row in frame.iter_mut() {
            for cell in row.iter_mut() {
                *cell = Cell { ch: ' ', fg: Color::Reset, bg: Color::Rgb { r: 0, g: 5, b: 0 } };
            }
        }

        let left_w = (w * 30 / 100).max(10).min(w);
        let center_w = (w * 10 / 100).max(8).min(w.saturating_sub(left_w));
        let center_x = left_w;
        let right_x = left_w + center_w;
        let right_w = w.saturating_sub(right_x).min(w * 30 / 100 + 10);

        let put = |frame: &mut Frame, x: usize, y: usize, ch: char, fg: Color| {
            if x < w && y < h {
                frame[y][x] = Cell { ch, fg, bg: Color::Rgb { r: 0, g: 5, b: 0 } };
            }
        };

        // input lines
        let start = self.input_lines.len().saturating_sub(h.saturating_sub(2));
        for (row, line) in self.input_lines[start..].iter().enumerate() {
            let y = row + 1;
            if y >= h { break; }
            let truncated: String = line.text.chars().take(left_w.saturating_sub(1)).collect();
            for (i, ch) in truncated.chars().enumerate() {
                put(&mut frame, i, y, ch, line.color);
            }
        }

        // center filter box
        let filter_lines = ["┌─FILTER─┐", "│ mutate │", "│  grok  │", "│  json  │", "└────────┘"];
        let box_start_y = h / 2 - filter_lines.len() / 2;
        let yel = Color::Rgb { r: 255, g: 220, b: 0 };
        for (i, &line) in filter_lines.iter().enumerate() {
            let y = box_start_y + i;
            if y >= h { break; }
            for (j, ch) in line.chars().enumerate() {
                let x = center_x + j;
                if x < center_x + center_w {
                    put(&mut frame, x, y, ch, yel);
                }
            }
        }

        // output lines
        let start = self.output_lines.len().saturating_sub(h.saturating_sub(2));
        for (row, line) in self.output_lines[start..].iter().enumerate() {
            let y = row + 1;
            if y >= h { break; }
            let truncated: String = line.text.chars().take(right_w.saturating_sub(1)).collect();
            for (i, ch) in truncated.chars().enumerate() {
                put(&mut frame, right_x + i, y, ch, line.color);
            }
        }

        // particles
        for p in &self.particles {
            let x = p.x as usize;
            let y = p.y as usize;
            if x < w && y < h {
                frame[y][x] = Cell { ch: '·', fg: p.color, bg: Color::Rgb { r: 0, g: 5, b: 0 } };
            }
        }

        // header
        let header = "INPUT";
        for (i, ch) in header.chars().enumerate() {
            put(&mut frame, i, 0, ch, Color::Rgb { r: 200, g: 200, b: 200 });
        }
        let out_hdr = "OUTPUT (JSON)";
        for (i, ch) in out_hdr.chars().enumerate() {
            put(&mut frame, right_x + i, 0, ch, Color::Rgb { r: 50, g: 200, b: 50 });
        }

        frame
    }
}
