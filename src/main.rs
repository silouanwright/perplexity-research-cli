use anyhow::Result;
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use urlencoding::encode;

#[derive(Debug, Serialize, Deserialize)]
struct Config {
    #[serde(default = "default_browser")]
    browser: String,
    #[serde(default = "default_refocus")]
    refocus: bool,
}

fn default_browser() -> String {
    "edge".to_string()
}

fn default_refocus() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Config {
            browser: default_browser(),
            refocus: default_refocus(),
        }
    }
}

#[derive(Parser)]
#[command(name = "prx")]
#[command(about = "Open Perplexity AI in Research mode from terminal", long_about = None)]
struct Cli {
    #[arg(help = "The research query to search for")]
    query: Vec<String>,

    #[arg(
        long,
        help = "Browser to use (edge, chrome, safari)"
    )]
    browser: Option<String>,

    #[arg(long, help = "Don't refocus the original app after opening")]
    no_refocus: bool,

    #[arg(long, help = "Install the Chrome extension")]
    install_extension: bool,

    #[arg(short, long, help = "Print version information")]
    version: bool,

    #[arg(long, help = "Initialize config file with defaults")]
    init_config: bool,
}

fn get_config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap())
        .join("prx")
        .join("config.toml")
}

fn load_config() -> Config {
    let config_path = get_config_path();

    if config_path.exists() {
        let contents = fs::read_to_string(&config_path).unwrap_or_default();
        toml::from_str(&contents).unwrap_or_default()
    } else {
        Config::default()
    }
}

fn init_config() -> Result<()> {
    let config_path = get_config_path();
    let config_dir = config_path.parent().unwrap();

    fs::create_dir_all(config_dir)?;

    let default_config = Config::default();
    let toml_string = toml::to_string_pretty(&default_config)?;

    fs::write(&config_path, toml_string)?;

    println!("✅ Config file created at: {}", config_path.display());
    println!("\nExample config:");
    println!("# ~/.config/prx/config.toml");
    println!("browser = \"chrome\"  # Options: edge, chrome, safari");
    println!("refocus = true      # Return focus to original app");

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    if cli.version {
        println!("prx v{}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if cli.init_config {
        return init_config();
    }

    if cli.install_extension {
        return install_extension();
    }

    if cli.query.is_empty() {
        eprintln!("Usage: prx \"your research query\"");
        eprintln!("\nTip: Use natural language questions, not keywords!");
        eprintln!("Good: prx \"how do I implement retry logic with exponential backoff in Python?\"");
        eprintln!("Bad:  prx \"python retry exponential backoff\"");
        std::process::exit(1);
    }

    let config = load_config();
    let browser = cli.browser.unwrap_or(config.browser);
    let refocus = !cli.no_refocus && config.refocus;

    let query = cli.query.join(" ");
    open_perplexity(&query, &browser, !refocus)?;

    Ok(())
}

fn find_available_browser() -> Result<String> {
    let browsers = [
        ("Microsoft Edge", "edge"),
        ("Google Chrome", "chrome"),
        ("Safari", "safari"),
    ];

    for (app_name, key) in browsers {
        let output = Command::new("osascript")
            .arg("-e")
            .arg(format!("tell application \"System Events\" to get exists application process \"{}\"", app_name))
            .output()?;

        let exists = String::from_utf8_lossy(&output.stdout).trim() == "true";
        if exists {
            return Ok(key.to_string());
        }
    }

    Err(anyhow::anyhow!("No supported browser found. Please install Chrome, Edge, or Safari."))
}

fn open_perplexity(query: &str, browser: &str, no_refocus: bool) -> Result<()> {
    let encoded_query = encode(query);

    println!("🔍 Query: {}", query);
    println!("🔬 Opening Perplexity Research...");

    let current_app = if !no_refocus {
        Some(get_current_app()?)
    } else {
        None
    };

    if let Some(ref app) = current_app {
        println!("📱 Current app: {}", app);
    }

    let browser_name = match browser {
        "edge" => "Microsoft Edge",
        "chrome" => "Google Chrome",
        "safari" => "Safari",
        _ => {
            println!("⚠️  Unknown browser '{}', attempting to find available browser...", browser);
            match find_available_browser() {
                Ok(found) => {
                    println!("✅ Found: {}", found);
                    match found.as_str() {
                        "edge" => "Microsoft Edge",
                        "chrome" => "Google Chrome",
                        "safari" => "Safari",
                        _ => "Microsoft Edge",
                    }
                }
                Err(e) => {
                    return Err(anyhow::anyhow!("Browser error: {}", e));
                }
            }
        }
    };

    let url = format!("https://www.perplexity.ai?research_query={}", encoded_query);

    let mut script = format!(
        r#"tell application "{}" to tell front window to make new tab with properties {{URL:"{}"}}"#,
        browser_name, url
    );

    if let Some(ref app) = current_app {
        script.push_str(&format!(r#"
tell application "{}" to activate"#, app));
    }

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()?;

    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        if error.contains("Can't get window") || error.contains("doesn't understand") {
            println!("⚠️  No browser window open. Opening new window...");

            let new_script = format!(
                r#"tell application "{}" to open location "{}""#,
                browser_name, url
            );

            Command::new("osascript")
                .arg("-e")
                .arg(&new_script)
                .output()?;
        } else {
            return Err(anyhow::anyhow!("Failed to open browser: {}", error));
        }
    }

    println!("✅ Research running");
    if let Some(app) = current_app {
        println!("💡 Back in {}!", app);
    }
    println!("📌 Tab created and research running");

    Ok(())
}

fn get_current_app() -> Result<String> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg("tell application \"System Events\" to get name of first application process whose frontmost is true")
        .output()?;

    let app = String::from_utf8_lossy(&output.stdout).trim().to_string();

    let app = match app.as_str() {
        "stable" => "Warp".to_string(),
        _ => app,
    };

    Ok(app)
}

fn install_extension() -> Result<()> {
    let config_dir = dirs::config_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap())
        .join("prx");

    let ext_dir = config_dir.join("chrome-extension");

    fs::create_dir_all(&ext_dir)?;

    const MANIFEST: &str = include_str!("../assets/chrome-extension/manifest.json");
    const CONTENT_JS: &str = include_str!("../assets/chrome-extension/content.js");
    const POPUP_HTML: &str = include_str!("../assets/chrome-extension/popup.html");
    const BACKGROUND_JS: &str = include_str!("../assets/chrome-extension/background.js");
    const ICON_PNG: &[u8] = include_bytes!("../assets/chrome-extension/icon.png");

    fs::write(ext_dir.join("manifest.json"), MANIFEST)?;
    fs::write(ext_dir.join("content.js"), CONTENT_JS)?;
    fs::write(ext_dir.join("popup.html"), POPUP_HTML)?;
    fs::write(ext_dir.join("background.js"), BACKGROUND_JS)?;
    fs::write(ext_dir.join("icon.png"), ICON_PNG)?;

    println!("✅ Extension installed at: {}", ext_dir.display());
    println!("\nTo enable the extension:");
    println!("1. Open Chrome/Edge and go to chrome://extensions/ or edge://extensions/");
    println!("2. Enable Developer Mode");
    println!("3. Click 'Load unpacked'");
    println!("4. Select: {}", ext_dir.display());

    if cfg!(target_os = "macos") {
        println!("\nOpening extensions page...");
        Command::new("open")
            .arg("chrome://extensions")
            .spawn()?;
    }

    Ok(())
}