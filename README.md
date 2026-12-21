<img width="317" height="559" alt="Screenshot from 2026-08-09 12-11-47" src="https://github.com/user-attachments/assets/046c339f-afda-4f6c-8f42-8ed08ad78062" />
<img width="1105" height="559" alt="image" src="https://github.com/user-attachments/assets/c6b200ef-49c9-41c0-9ea1-27425b54015c" />


## Warning

Stable releases / Pre-releases and beta versions are published only on GitHub.

# kyuuriqstats

A simple system information fetcher written in Rust.

## Features

- OS
- Window Manager / Desktop Environment
- Shell
- Uptime

## Modules

- Weather

## Start

Add `kyuuriqstats` to the end of your `config.fish` (or run it from any other shell / Windows Terminal).

On Windows, double-clicking the `.exe` in Explorer keeps the window open (`Press Enter to exit...`) so the output can be read. When started from `cmd`, PowerShell or Windows Terminal it exits on its own as usual.

## Usage

- `kyuuriqstats` — system info and weather
- `kyuuriqstats --stats` — system info only
- `kyuuriqstats --weather` — weather only
- `kyuuriqstats --weather <city>` — weather for a specific city
- `kyuuriqstats --set-location <city>` — save a default city
- `kyuuriqstats --all` — system info and weather
- `kyuuriqstats --help` — show usage

## Saved location

The saved city is stored in the user config directory:

- Linux: `$XDG_CONFIG_HOME/kyuuriqstats/location` (defaults to `~/.config/kyuuriqstats/location`)
- Windows: `%APPDATA%\kyuuriqstats\location`
- macOS: `~/.config/kyuuriqstats/location`

If no city is saved, the location is detected by IP (ipapi.co, with ipinfo.io as a fallback).

## Requirements

- Linux, Windows or macOS
- Rust 1.88+ (edition 2024)
- Internet connection (for the weather module)

## Build

cargo build --release

## Test

cargo test

## Run

cargo run --release
