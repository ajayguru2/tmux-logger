use chrono::Local;
use clap::Parser;
use std::fs::OpenOptions;
use std::io::Write;
use std::process::Command;
use std::thread;
use std::time::Duration;

#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// The tmux session name to log
    #[arg(short, long)]
    session: String,

    /// Output log file path
    #[arg(short, long, default_value = "tmux_session.log")]
    output: String,

    /// Polling interval in seconds
    #[arg(short, long, default_value = "1")]
    interval: u64,

    /// Number of lines to capture from scrollback history
    #[arg(short = 'l', long, default_value = "1000")]
    history_limit: u32,
}

fn capture_tmux_pane(session: &str, history_limit: u32) -> Result<String, String> {
    let output = Command::new("tmux")
        .args([
            "capture-pane",
            "-t",
            session,
            "-p",
            "-S",
            &format!("-{}", history_limit),
        ])
        .output()
        .map_err(|e| format!("Failed to execute tmux: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("tmux command failed: {}", stderr));
    }

    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn append_to_log(file_path: &str, content: &str, timestamp: &str) -> std::io::Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file_path)?;

    writeln!(file, "\n--- Snapshot at {} ---", timestamp)?;
    writeln!(file, "{}", content)?;

    Ok(())
}

fn list_tmux_sessions() -> Result<Vec<String>, String> {
    let output = Command::new("tmux")
        .args(["list-sessions", "-F", "#{session_name}"])
        .output()
        .map_err(|e| format!("Failed to list tmux sessions: {}", e))?;

    if !output.status.success() {
        return Err("No tmux sessions found or tmux not running".to_string());
    }

    let sessions: Vec<String> = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect();

    Ok(sessions)
}

fn main() {
    let args = Args::parse();

    println!("Tmux Session Logger");
    println!("==================");
    println!("Session: {}", args.session);
    println!("Output file: {}", args.output);
    println!("Polling interval: {}s", args.interval);
    println!("History limit: {} lines", args.history_limit);
    println!();

    if Command::new("tmux").arg("-V").output().is_err() {
        eprintln!("Error: tmux is not installed or not in PATH");
        std::process::exit(1);
    }

    match list_tmux_sessions() {
        Ok(sessions) => {
            println!("Available tmux sessions: {:?}", sessions);
            if !sessions.contains(&args.session) {
                eprintln!(
                    "Warning: Session '{}' not found. Available: {:?}",
                    args.session, sessions
                );
            }
        }
        Err(e) => {
            eprintln!("Warning: {}", e);
        }
    }

    println!("\nStarting to log... (Press Ctrl+C to stop)\n");

    let mut last_content = String::new();

    loop {
        match capture_tmux_pane(&args.session, args.history_limit) {
            Ok(content) => {
                if content != last_content {
                    let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

                    match append_to_log(&args.output, &content, &timestamp) {
                        Ok(_) => {
                            println!("[{}] Logged {} bytes", timestamp, content.len());
                        }
                        Err(e) => {
                            eprintln!("Error writing to log file: {}", e);
                        }
                    }

                    last_content = content;
                }
            }
            Err(e) => {
                eprintln!("Error capturing tmux pane: {}", e);
            }
        }

        thread::sleep(Duration::from_secs(args.interval));
    }
}
