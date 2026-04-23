mod animations;

use clap::{Parser, Subcommand};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute, queue,
    style::{Print, SetBackgroundColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};
use std::time::{Duration, Instant};

use animations::{
    AnimationConfig, AuroraColor, Charset, Frame, Intensity, PetType, TimeOfDay, Wind,
    create_animation, get_registry,
};

#[derive(Parser)]
#[command(name = "terminal-art", about = "Beautiful terminal animations for your CLI", version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List all available animations with descriptions
    List,
    /// Show detailed info and usage for a specific animation
    Info { name: String },
    /// Play an animation
    Play {
        #[command(subcommand)]
        animation: PlayAnim,
    },
}

#[derive(Subcommand)]
enum PlayAnim {
    /// A cozy fireplace with dancing flames
    Fireplace {
        #[arg(short, long, default_value = "30")] speed: u64,
        #[arg(long, default_value = "medium", value_parser = ["low","medium","high"])] intensity: String,
        #[arg(long, default_value = "none", value_parser = ["none","left","right"])] wind: String,
    },
    /// Ocean waves with fish, a boat, and a sun or moon
    Ocean {
        #[arg(short, long, default_value = "30")] speed: u64,
        #[arg(long, default_value = "day", value_parser = ["day","sunset","night"])] time: String,
        #[arg(long)] storm: bool,
        #[arg(long, default_value = "none", value_parser = ["none","left","right"])] wind: String,
    },
    /// An adorable ASCII pet that walks, sits, and plays
    Pet {
        #[arg(short, long, default_value = "15")] speed: u64,
        #[arg(long, default_value = "cat", value_parser = ["cat","dog","bunny","pikachu"])] pet_type: String,
        #[arg(long, default_value = "Pixel")] pet_name: String,
    },
    /// The Matrix digital rain
    Matrix {
        #[arg(short, long, default_value = "20")] speed: u64,
        #[arg(long, default_value = "katakana", value_parser = ["ascii","katakana","binary","mixed"])] charset: String,
    },
    /// Fly through a 3D starfield at warp speed
    Starfield {
        #[arg(short, long, default_value = "30")] speed: u64,
        #[arg(long, default_value = "200")] stars: usize,
        #[arg(long)] warp: bool,
    },
    /// Snowflakes falling and accumulating on the ground
    Snow {
        #[arg(short, long, default_value = "25")] speed: u64,
        #[arg(long, default_value = "medium", value_parser = ["low","medium","high"])] intensity: String,
        #[arg(long, default_value = "none", value_parser = ["none","left","right"])] wind: String,
    },
    /// Aurora borealis - the northern lights dance
    Aurora {
        #[arg(short, long, default_value = "15")] speed: u64,
        #[arg(long, default_value = "green", value_parser = ["green","blue","purple","rainbow"])] aurora_color: String,
    },
    /// Classic DVD logo bouncing around the terminal
    Dvd { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Conway's Game of Life
    Conway { #[arg(short, long, default_value = "15")] speed: u64 },
    /// Dijkstra's Pathfinding
    Dijkstra { #[arg(short, long, default_value = "20")] speed: u64 },
    /// Pulsing Mandelbrot zoom
    Mandelbrot { #[arg(short, long, default_value = "15")] speed: u64 },
    /// Terminal equalizer spectrum
    Equalizer { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Rotating wireframe tesseract
    Tesseract { #[arg(short, long, default_value = "30")] speed: u64 },
    /// ASCII fluid dynamics - smoke rising from heat sources
    Fluid { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Logstash pipeline
    Logstash { #[arg(short, long, default_value = "20")] speed: u64 },
    /// MOBA Minion Clash
    Minionclash { #[arg(short, long, default_value = "20")] speed: u64 },
    /// Scrolling noise terrain
    Noise { #[arg(short, long, default_value = "20")] speed: u64 },
    /// Oscilloscope sine waves
    Oscilloscope { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Bass drop shockwaves
    Shockwave { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Glowing Aegis - pulsing shield relic with embers
    Aegis { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Breakout - autonomous Breakout-style ball game
    Breakout { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Snake - autonomous snake hunting apples
    Snake { #[arg(short, long, default_value = "12")] speed: u64 },
    /// Pipes - classic screensaver pipes growing across the terminal
    Pipes { #[arg(short, long, default_value = "20")] speed: u64 },
    /// Wormhole - fly through a space tunnel at warp speed
    Wormhole { #[arg(short, long, default_value = "30")] speed: u64 },
    /// Rave - DJ concert with headbanging crowd
    Rave { #[arg(short, long, default_value = "30")] speed: u64 },
}

fn play_anim_to_config(anim: PlayAnim) -> (&'static str, AnimationConfig) {
    match anim {
        PlayAnim::Fireplace { speed, intensity, wind } => ("fireplace", AnimationConfig {
            speed: speed.clamp(1,120),
            intensity: match intensity.as_str() { "low" => Intensity::Low, "high" => Intensity::High, _ => Intensity::Medium },
            wind: match wind.as_str() { "left" => Wind::Left, "right" => Wind::Right, _ => Wind::None },
            ..Default::default()
        }),
        PlayAnim::Ocean { speed, time, storm, wind } => ("ocean", AnimationConfig {
            speed: speed.clamp(1,120),
            time_of_day: match time.as_str() { "sunset" => TimeOfDay::Sunset, "night" => TimeOfDay::Night, _ => TimeOfDay::Day },
            storm,
            wind: match wind.as_str() { "left" => Wind::Left, "right" => Wind::Right, _ => Wind::None },
            ..Default::default()
        }),
        PlayAnim::Pet { speed, pet_type, pet_name } => ("pet", AnimationConfig {
            speed: speed.clamp(1,120),
            pet_type: match pet_type.as_str() { "dog" => PetType::Dog, "bunny" => PetType::Bunny, "pikachu" => PetType::Pikachu, _ => PetType::Cat },
            pet_name,
            ..Default::default()
        }),
        PlayAnim::Matrix { speed, charset } => ("matrix", AnimationConfig {
            speed: speed.clamp(1,120),
            charset: match charset.as_str() { "ascii" => Charset::Ascii, "binary" => Charset::Binary, "mixed" => Charset::Mixed, _ => Charset::Katakana },
            ..Default::default()
        }),
        PlayAnim::Starfield { speed, stars, warp } => ("starfield", AnimationConfig { speed: speed.clamp(1,120), star_count: stars, warp, ..Default::default() }),
        PlayAnim::Snow { speed, intensity, wind } => ("snow", AnimationConfig {
            speed: speed.clamp(1,120),
            intensity: match intensity.as_str() { "low" => Intensity::Low, "high" => Intensity::High, _ => Intensity::Medium },
            wind: match wind.as_str() { "left" => Wind::Left, "right" => Wind::Right, _ => Wind::None },
            ..Default::default()
        }),
        PlayAnim::Aurora { speed, aurora_color } => ("aurora", AnimationConfig {
            speed: speed.clamp(1,120),
            aurora_color: match aurora_color.as_str() { "blue" => AuroraColor::Blue, "purple" => AuroraColor::Purple, "rainbow" => AuroraColor::Rainbow, _ => AuroraColor::Green },
            ..Default::default()
        }),
        PlayAnim::Dvd { speed } => ("dvd", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Conway { speed } => ("conway", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Dijkstra { speed } => ("dijkstra", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Mandelbrot { speed } => ("mandelbrot", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Equalizer { speed } => ("equalizer", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Tesseract { speed } => ("tesseract", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Fluid { speed } => ("fluid", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Logstash { speed } => ("logstash", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Minionclash { speed } => ("minionclash", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Noise { speed } => ("noise", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Oscilloscope { speed } => ("oscilloscope", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Shockwave { speed } => ("shockwave", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Aegis { speed } => ("aegis", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Breakout { speed } => ("breakout", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Snake { speed } => ("snake", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Pipes { speed } => ("pipes", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Wormhole { speed } => ("wormhole", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
        PlayAnim::Rave { speed } => ("rave", AnimationConfig { speed: speed.clamp(1,120), ..Default::default() }),
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::List => cmd_list(),
        Commands::Info { name } => cmd_info(&name),
        Commands::Play { animation } => {
            let (name, config) = play_anim_to_config(animation);
            cmd_play(name, config);
        }
    }
}

fn cmd_list() {
    let registry = get_registry();
    println!();
    println!("  Terminal Art - Available Animations");
    println!("  -------------------------------------------------");
    for entry in &registry {
        println!("  {:<12}  {}", entry.name, entry.description);
    }
    println!();
    println!("  Run 'terminal-art info <name>' for animation-specific arguments.");
    println!("  Run 'terminal-art play <name> [OPTIONS]' to start an animation.");
    println!("  Press q or Ctrl+C to exit any animation.");
    println!();
}

fn cmd_info(name: &str) {
    let registry = get_registry();
    if let Some(entry) = registry.iter().find(|e| e.name == name) {
        println!();
        println!("  {}", entry.description);
        println!("  -------------------------------------------------");
        println!("  Usage:  terminal-art play {} [OPTIONS]", entry.name);
        println!();
        println!("  Animation-specific options:");
        for line in entry.extra_help.lines() { println!("  {}", line); }
        println!();
        println!("  Global options:");
        println!("  --speed <FPS>     Frames per second (default: 30)");
        println!();
    } else {
        eprintln!("Unknown animation '{}'. Run 'terminal-art list' to see all.", name);
        std::process::exit(1);
    }
}

fn cmd_play(name: &str, config: AnimationConfig) {
    let mut anim = match create_animation(name) {
        Some(a) => a,
        None => { eprintln!("Unknown animation '{}'. Run 'terminal-art list' to see all.", name); std::process::exit(1); }
    };
    if let Err(e) = run_animation(anim.as_mut(), &config) {
        eprintln!("Animation error: {}", e);
        let mut stdout = stdout();
        let _ = execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show);
        let _ = terminal::disable_raw_mode();
        std::process::exit(1);
    }
}

fn run_animation(animation: &mut dyn animations::Animation, config: &AnimationConfig) -> std::io::Result<()> {
    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;
    let frame_duration = Duration::from_millis(1000 / config.speed.max(1));
    let mut frame_num = 0u64;
    let mut prev_render: Option<Frame> = None;
    loop {
        let frame_start = Instant::now();
        let (width, height) = terminal::size()?;
        while event::poll(Duration::from_millis(0))? {
            match event::read()? {
                Event::Key(key) => match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => { execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?; terminal::disable_raw_mode()?; return Ok(()); }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => { execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?; terminal::disable_raw_mode()?; return Ok(()); }
                    _ => {}
                },
                Event::Resize(_, _) => { prev_render = None; execute!(stdout, terminal::Clear(ClearType::All))?; }
                _ => {}
            }
        }
        animation.update(frame_num, width, height, config);
        let current = animation.render(width, height);
        diff_render(&mut stdout, &current, prev_render.as_ref(), width, height)?;
        stdout.flush()?;
        prev_render = Some(current);
        frame_num += 1;
        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration { std::thread::sleep(frame_duration - elapsed); }
    }
}

fn diff_render(stdout: &mut impl Write, current: &Frame, prev: Option<&Frame>, width: u16, height: u16) -> std::io::Result<()> {
    let w = width as usize; let h = height as usize;
    for row in 0..h.min(current.len()) {
        for col in 0..w.min(current[row].len()) {
            let cell = &current[row][col];
            let changed = prev.map_or(true, |p| p.get(row).and_then(|r| r.get(col)).map_or(true, |c| c != cell));
            if changed {
                queue!(stdout, cursor::MoveTo(col as u16, row as u16), SetForegroundColor(cell.fg), SetBackgroundColor(cell.bg), Print(cell.ch))?;
            }
        }
    }
    Ok(())
}
