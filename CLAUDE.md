# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo build              # Debug build
cargo build --release    # Release build
cargo run -- --help      # Run with help
cargo run -- -s <session> -o <output.log>  # Run the logger
```

## Project Overview

`tmux_logger` is a Rust CLI tool that captures tmux session output by polling at configurable intervals. It only logs when content changes to avoid duplicate entries.

### CLI Arguments (via clap derive)
- `-s, --session` - Target tmux session name (required)
- `-o, --output` - Log file path (default: tmux_session.log)
- `-i, --interval` - Polling interval in seconds (default: 1)
- `-l, --history-limit` - Scrollback lines to capture (default: 1000)

### Key Functions
- `capture_tmux_pane()` - Runs `tmux capture-pane` to get terminal content
- `append_to_log()` - Writes timestamped snapshots to log file
- `list_tmux_sessions()` - Enumerates available tmux sessions

### Dependencies
- `clap` with derive feature for argument parsing
- `chrono` for timestamps

### Owner Overview
This is a personal project to log tmux sessions for later review. The focus is to learn Rust. This is my first time with Rust, so feedback is welcome and focus on making me learn rust. I have experience with Java, Python, and JavaScript.


### Note Taking
Maintain a notebook of insights, challenges, and learning points encountered while working on this project. This will help track progress and areas for improvement in Rust programming. Do this without me asking. Keep the notes clean and organized.