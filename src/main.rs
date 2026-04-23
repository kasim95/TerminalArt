mod animations;

use clap::{Parser, Subcommand};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyModifiers},
    execute, queue,
    style::{Color, Print, SetBackgroundColor, SetForegroundColor},
    terminal::{self, ClearType},
};
use std::io::{stdout, Write};
use std::time::{Duration, Instant};

use animations::{
    AnimationConfig, AnimationEntry, AuroraColor, Charset, Frame, Intensity, PetType, TimeOfDay, Wind,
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
    /// Play an animation (omit name to select interactively)
    Play {
        #[command(subcommand)]
        animation: Option<PlayAnim>,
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
    /// Concentric expanding shockwave rings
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
        Commands::Play { animation: Some(anim) } => {
            let (name, config) = play_anim_to_config(anim);
            cmd_play(name, config);
        }
        Commands::Play { animation: None } => {
            if let Err(e) = interactive_select_and_play() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
        }
    }
}

// ── Interactive menu types ────────────────────────────────────────────────────

enum ParamVal {
    Choice(Vec<&'static str>, usize), // choices, current index
    Numeric { val: u64, min: u64, max: u64, step: u64 },
    Flag(bool),
}

struct Param {
    label: &'static str,
    val: ParamVal,
}

impl Param {
    fn format(&self) -> String {
        match &self.val {
            ParamVal::Choice(opts, idx) => opts[*idx].to_string(),
            ParamVal::Numeric { val, .. } => val.to_string(),
            ParamVal::Flag(b) => if *b { "on".to_string() } else { "off".to_string() },
        }
    }

    fn adjust(&mut self, dir: i32) {
        match &mut self.val {
            ParamVal::Choice(opts, idx) => {
                let n = opts.len();
                *idx = ((*idx as i32 + dir).rem_euclid(n as i32)) as usize;
            }
            ParamVal::Numeric { val, min, max, step } => {
                if dir > 0 { *val = (*val + *step).min(*max); }
                else if dir < 0 { *val = val.saturating_sub(*step).max(*min); }
            }
            ParamVal::Flag(b) => { *b = !*b; }
        }
    }
}

fn default_params(name: &str) -> Vec<Param> {
    let mut params = vec![];
    let speed_default: u64 = match name {
        "pet" => 15, "snake" => 12,
        "aurora" | "conway" | "mandelbrot" => 15,
        "matrix" | "dijkstra" | "logstash" | "minionclash" | "noise" | "pipes" => 20,
        "snow" => 25,
        _ => 30,
    };
    params.push(Param { label: "speed (fps)", val: ParamVal::Numeric { val: speed_default, min: 1, max: 120, step: 5 } });

    match name {
        "fireplace" | "snow" => {
            params.push(Param { label: "intensity", val: ParamVal::Choice(vec!["low","medium","high"], 1) });
            params.push(Param { label: "wind",      val: ParamVal::Choice(vec!["none","left","right"], 0) });
        }
        "ocean" => {
            params.push(Param { label: "time",  val: ParamVal::Choice(vec!["day","sunset","night"], 0) });
            params.push(Param { label: "storm", val: ParamVal::Flag(false) });
            params.push(Param { label: "wind",  val: ParamVal::Choice(vec!["none","left","right"], 0) });
        }
        "pet" => {
            params.push(Param { label: "pet type", val: ParamVal::Choice(vec!["cat","dog","bunny","pikachu"], 0) });
        }
        "matrix" => {
            params.push(Param { label: "charset", val: ParamVal::Choice(vec!["katakana","ascii","binary","mixed"], 0) });
        }
        "starfield" => {
            params.push(Param { label: "stars", val: ParamVal::Numeric { val: 200, min: 50, max: 500, step: 50 } });
            params.push(Param { label: "warp",  val: ParamVal::Flag(false) });
        }
        "aurora" => {
            params.push(Param { label: "color", val: ParamVal::Choice(vec!["green","blue","purple","rainbow"], 0) });
        }
        _ => {}
    }
    params
}

fn build_config_from_params(name: &str, params: &[Param]) -> AnimationConfig {
    let mut config = AnimationConfig::default();
    for p in params {
        match p.label {
            "speed (fps)" => {
                if let ParamVal::Numeric { val, .. } = p.val { config.speed = val; }
            }
            "intensity" => {
                if let ParamVal::Choice(ref opts, idx) = p.val {
                    config.intensity = match opts[idx] { "low" => Intensity::Low, "high" => Intensity::High, _ => Intensity::Medium };
                }
            }
            "wind" => {
                if let ParamVal::Choice(ref opts, idx) = p.val {
                    config.wind = match opts[idx] { "left" => Wind::Left, "right" => Wind::Right, _ => Wind::None };
                }
            }
            "time" => {
                if let ParamVal::Choice(ref opts, idx) = p.val {
                    config.time_of_day = match opts[idx] { "sunset" => TimeOfDay::Sunset, "night" => TimeOfDay::Night, _ => TimeOfDay::Day };
                }
            }
            "storm" => {
                if let ParamVal::Flag(b) = p.val { config.storm = b; }
            }
            "pet type" => {
                if let ParamVal::Choice(ref opts, idx) = p.val {
                    config.pet_type = match opts[idx] { "dog" => PetType::Dog, "bunny" => PetType::Bunny, "pikachu" => PetType::Pikachu, _ => PetType::Cat };
                }
            }
            "charset" => {
                if let ParamVal::Choice(ref opts, idx) = p.val {
                    config.charset = match opts[idx] { "ascii" => Charset::Ascii, "binary" => Charset::Binary, "mixed" => Charset::Mixed, _ => Charset::Katakana };
                }
            }
            "stars" => {
                if let ParamVal::Numeric { val, .. } = p.val { config.star_count = val as usize; }
            }
            "warp" => {
                if let ParamVal::Flag(b) = p.val { config.warp = b; }
            }
            "color" => {
                if let ParamVal::Choice(ref opts, idx) = p.val {
                    config.aurora_color = match opts[idx] { "blue" => AuroraColor::Blue, "purple" => AuroraColor::Purple, "rainbow" => AuroraColor::Rainbow, _ => AuroraColor::Green };
                }
            }
            _ => {}
        }
    }
    // Default pet name
    if name == "pet" { config.pet_name = "Pixel".to_string(); }
    config
}

fn render_selection_menu(stdout: &mut impl Write, registry: &[AnimationEntry], selected: usize) -> std::io::Result<()> {
    let (width, height) = terminal::size()?;
    let w = width as usize;

    queue!(stdout, cursor::MoveTo(0, 0), SetBackgroundColor(Color::Rgb { r: 8, g: 8, b: 20 }), SetForegroundColor(Color::Rgb { r: 200, g: 200, b: 255 }))?;
    let title = "  Select Animation  (↑↓ navigate · Enter play · q quit)";
    let padded = format!("{:<width$}", title, width = w);
    queue!(stdout, Print(&padded))?;

    let list_h = (height as usize).saturating_sub(5);
    let start = if selected >= list_h { selected - list_h + 1 } else { 0 };
    let end = (start + list_h).min(registry.len());

    for (i, entry) in registry[start..end].iter().enumerate() {
        let real_i = start + i;
        let row = (i + 1) as u16;
        if row >= height { break; }
        queue!(stdout, cursor::MoveTo(0, row))?;
        if real_i == selected {
            queue!(stdout, SetBackgroundColor(Color::Rgb { r: 40, g: 40, b: 100 }), SetForegroundColor(Color::Rgb { r: 255, g: 220, b: 80 }))?;
            let line = format!(" ❯ {:<12}  {}", entry.name, entry.description);
            queue!(stdout, Print(format!("{:<width$}", line, width = w)))?;
        } else {
            queue!(stdout, SetBackgroundColor(Color::Rgb { r: 8, g: 8, b: 20 }), SetForegroundColor(Color::Rgb { r: 180, g: 180, b: 220 }))?;
            let line = format!("   {:<12}  {}", entry.name, entry.description);
            queue!(stdout, Print(format!("{:<width$}", line, width = w)))?;
        }
    }
    // Clear remaining rows
    for row in (end - start + 1) as u16..height.saturating_sub(1) {
        queue!(stdout, cursor::MoveTo(0, row), SetBackgroundColor(Color::Rgb { r: 8, g: 8, b: 20 }))?;
        queue!(stdout, Print(format!("{:<width$}", "", width = w)))?;
    }
    Ok(())
}

fn render_param_menu(stdout: &mut impl Write, name: &str, desc: &str, params: &[Param], selected: usize) -> std::io::Result<()> {
    let (width, height) = terminal::size()?;
    let w = width as usize;

    queue!(stdout, cursor::MoveTo(0, 0), SetBackgroundColor(Color::Rgb { r: 8, g: 20, b: 8 }), SetForegroundColor(Color::Rgb { r: 200, g: 255, b: 200 }))?;
    let title = format!("  Configure: {}  (↑↓ select · ←→ change · Enter play · Esc back)", name);
    queue!(stdout, Print(format!("{:<width$}", title, width = w)))?;

    queue!(stdout, cursor::MoveTo(0, 1), SetBackgroundColor(Color::Rgb { r: 8, g: 20, b: 8 }), SetForegroundColor(Color::Rgb { r: 140, g: 200, b: 140 }))?;
    queue!(stdout, Print(format!("  {:<width$}", desc, width = w.saturating_sub(2))))?;

    for (i, p) in params.iter().enumerate() {
        let row = (i + 3) as u16;
        if row >= height { break; }
        queue!(stdout, cursor::MoveTo(0, row))?;
        if i == selected {
            queue!(stdout, SetBackgroundColor(Color::Rgb { r: 30, g: 70, b: 30 }), SetForegroundColor(Color::Rgb { r: 255, g: 220, b: 80 }))?;
            let line = format!(" ❯ {:<20}  [ {} ]", p.label, p.format());
            queue!(stdout, Print(format!("{:<width$}", line, width = w)))?;
        } else {
            queue!(stdout, SetBackgroundColor(Color::Rgb { r: 8, g: 20, b: 8 }), SetForegroundColor(Color::Rgb { r: 180, g: 220, b: 180 }))?;
            let line = format!("   {:<20}  {}", p.label, p.format());
            queue!(stdout, Print(format!("{:<width$}", line, width = w)))?;
        }
    }
    // Clear remaining rows
    for row in (params.len() + 3) as u16..height {
        queue!(stdout, cursor::MoveTo(0, row), SetBackgroundColor(Color::Rgb { r: 8, g: 20, b: 8 }))?;
        queue!(stdout, Print(format!("{:<width$}", "", width = w)))?;
    }
    Ok(())
}

fn interactive_select_and_play() -> std::io::Result<()> {
    let registry = get_registry();
    let mut stdout = stdout();
    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    let mut selected_anim = 0usize;
    let result = 'outer: loop {
        // Phase 1: animation selection
        execute!(stdout, terminal::Clear(ClearType::All))?;
        render_selection_menu(&mut stdout, &registry, selected_anim)?;
        stdout.flush()?;

        loop {
            match event::read()? {
                Event::Key(key) => match key.code {
                    KeyCode::Up   => { if selected_anim > 0 { selected_anim -= 1; } }
                    KeyCode::Down => { if selected_anim + 1 < registry.len() { selected_anim += 1; } }
                    KeyCode::Enter => {
                        // Phase 2: parameter configuration
                        let entry = &registry[selected_anim];
                        let mut params = default_params(entry.name);
                        let mut selected_param = 0usize;

                        execute!(stdout, terminal::Clear(ClearType::All))?;
                        render_param_menu(&mut stdout, entry.name, entry.description, &params, selected_param)?;
                        stdout.flush()?;

                        loop {
                            match event::read()? {
                                Event::Key(k) => match k.code {
                                    KeyCode::Up   => { if selected_param > 0 { selected_param -= 1; } }
                                    KeyCode::Down => { if selected_param + 1 < params.len() { selected_param += 1; } }
                                    KeyCode::Left  => { params[selected_param].adjust(-1); }
                                    KeyCode::Right => { params[selected_param].adjust(1); }
                                    KeyCode::Enter => {
                                        let config = build_config_from_params(entry.name, &params);
                                        break 'outer Ok((entry.name, config));
                                    }
                                    KeyCode::Esc | KeyCode::Char('b') => {
                                        // Back to selection
                                        execute!(stdout, terminal::Clear(ClearType::All))?;
                                        render_selection_menu(&mut stdout, &registry, selected_anim)?;
                                        stdout.flush()?;
                                        break; // break inner loop → continue outer
                                    }
                                    KeyCode::Char('q') => break 'outer Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "quit")),
                                    KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => break 'outer Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "quit")),
                                    _ => {}
                                },
                                _ => {}
                            }
                            render_param_menu(&mut stdout, entry.name, entry.description, &params, selected_param)?;
                            stdout.flush()?;
                        }
                    }
                    KeyCode::Char('q') | KeyCode::Esc => break 'outer Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "quit")),
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break 'outer Err(std::io::Error::new(std::io::ErrorKind::Interrupted, "quit")),
                    _ => {}
                },
                Event::Resize(_, _) => {
                    execute!(stdout, terminal::Clear(ClearType::All))?;
                }
                _ => {}
            }
            render_selection_menu(&mut stdout, &registry, selected_anim)?;
            stdout.flush()?;
        }
    };

    match result {
        Ok((name, config)) => {
            // Stay in alternate screen and run animation
            execute!(stdout, terminal::Clear(ClearType::All))?;
            let mut anim = match create_animation(name) {
                Some(a) => a,
                None => {
                    execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
                    terminal::disable_raw_mode()?;
                    eprintln!("Unknown animation '{}'", name);
                    return Ok(());
                }
            };
            let run_result = run_animation(anim.as_mut(), &config);
            // run_animation handles cleanup on exit; just propagate error
            run_result
        }
        Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {
            execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
            terminal::disable_raw_mode()?;
            Ok(())
        }
        Err(e) => {
            execute!(stdout, terminal::LeaveAlternateScreen, cursor::Show)?;
            terminal::disable_raw_mode()?;
            Err(e)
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
