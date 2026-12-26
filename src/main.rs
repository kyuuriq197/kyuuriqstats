mod weather;

use colored::*;
use std::env;
use std::path::Path;
use std::process::ExitCode;
use sysinfo::System;
use unicode_width::UnicodeWidthStr;

pub(crate) fn display_width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

pub(crate) fn pad_right(text: &str, width: usize) -> String {
    let current = display_width(text);

    if current >= width {
        text.to_string()
    } else {
        format!("{}{}", text, " ".repeat(width - current))
    }
}

pub(crate) fn pad_center(text: &str, width: usize) -> String {
    let current = display_width(text);

    if current >= width {
        return text.to_string();
    }

    let padding = width - current;
    let left = padding / 2;
    let right = padding - left;

    format!("{}{}{}", " ".repeat(left), text, " ".repeat(right))
}

fn get_desktop_environment() -> String {
    let vars = [
        "XDG_CURRENT_DESKTOP",
        "XDG_SESSION_DESKTOP",
        "DESKTOP_SESSION",
    ];

    for var in vars {
        if let Ok(value) = env::var(var)
            && !value.is_empty()
        {
            return value;
        }
    }

    #[cfg(windows)]
    let fallback = "DWM";

    #[cfg(not(windows))]
    let fallback = "Unknown";

    fallback.to_string()
}

fn get_shell() -> String {
    let shell = env::var("SHELL")
        .ok()
        .filter(|value| !value.is_empty())
        .or_else(|| env::var("COMSPEC").ok().filter(|value| !value.is_empty()));

    match shell {
        Some(path) => Path::new(&path)
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone()),
        None => "Unknown".to_string(),
    }
}

fn clean_os_name(name: &str) -> &str {
    let name = name.trim();
    let name = name.strip_prefix("Linux ").unwrap_or(name);
    let name = name.strip_suffix(" Linux").unwrap_or(name).trim();

    // sysinfo reports the kernel name on macOS.
    if name == "Darwin" { "macOS" } else { name }
}

fn get_uptime() -> String {
    let uptime = System::uptime();

    let days = uptime / 86_400;
    let hours = (uptime % 86_400) / 3_600;
    let minutes = (uptime % 3_600) / 60;

    if days > 0 {
        format!("{}d {}h {}m", days, hours, minutes)
    } else {
        format!("{}h {}m", hours, minutes)
    }
}

fn print_stats() {
    let os = System::name().unwrap_or_else(|| "Unknown".to_string());
    let os = clean_os_name(&os);

    let rows = [
        ("OS", os.to_string()),
        ("Shell", get_shell()),
        ("WM", get_desktop_environment()),
        ("Uptime", get_uptime()),
    ];

    let label_width = rows
        .iter()
        .map(|(label, _)| display_width(label))
        .max()
        .unwrap_or(0);

    let value_width = rows
        .iter()
        .map(|(_, value)| display_width(value))
        .max()
        .unwrap_or(0);

    let bar = "─".repeat(label_width + value_width + 4);

    println!("{}", "     ╭──────╮".blue());

    println!(
        "{}{}{}{}",
        "     │ ".blue(),
        "KQ".white().bold(),
        "SS".blue().bold(),
        " │".blue()
    );

    println!("{}", "     ╰──────╯".blue());

    println!("{}", format!("╭{}╮", bar).blue());

    for (label, value) in &rows {
        println!(
            "{}{}{}{}{}",
            "│ ".blue(),
            pad_right(label, label_width).white().bold(),
            "  ".blue(),
            pad_right(value, value_width).blue().bold(),
            " │".blue()
        );
    }

    println!("{}", format!("╰{}╯", bar).blue());
}

fn print_usage() {
    println!();
    println!("{}", "Usage:".white().bold());
    println!("  kyuuriqstats");
    println!("  kyuuriqstats --stats");
    println!("  kyuuriqstats --weather");
    println!("  kyuuriqstats --weather <city>");
    println!("  kyuuriqstats --set-location <city>");
    println!("  kyuuriqstats --all");
}

const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    // Old Windows consoles print raw escape codes unless VT processing is on.
    #[cfg(windows)]
    let _ = colored::control::set_virtual_terminal(true);

    let code = run();

    #[cfg(windows)]
    wait_for_enter_if_standalone();

    code
}

#[cfg(windows)]
fn wait_for_enter_if_standalone() {
    use std::io::{self, Write};
    use windows_sys::Win32::System::Console::GetConsoleProcessList;

    // When the exe is double-clicked in Explorer, it is the only process
    // attached to its console and the window would close as soon as we exit.
    // When started from cmd / PowerShell, the shell is attached too and keeps
    // the window open on its own.
    let mut processes = [0u32; 8];
    let count = unsafe { GetConsoleProcessList(processes.as_mut_ptr(), processes.len() as u32) };

    if count == 1 {
        println!();
        println!("{}", "Press Enter to exit...".bright_black());
        let _ = io::stdout().flush();

        let mut line = String::new();
        let _ = io::stdin().read_line(&mut line);
    }
}

fn run() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    let mut show_stats = true;
    let mut show_weather = true;
    let mut weather_city: Option<String> = None;

    if args.len() > 1 {
        match args[1].as_str() {
            "--stats" => {
                show_stats = true;
                show_weather = false;
            }

            "--weather" => {
                show_stats = false;
                show_weather = true;

                if args.len() > 2 {
                    weather_city = Some(args[2..].join(" "));
                }
            }

            "--set-location" => {
                if args.len() < 3 {
                    eprintln!("{}", "Error: city is required.".red().bold());
                    println!();
                    println!("Example:");
                    println!("  kyuuriqstats --set-location Люберцы");
                    return ExitCode::from(EXIT_USAGE);
                }

                let city = args[2..].join(" ");

                match weather::set_location(&city) {
                    Ok(saved) => {
                        println!(
                            "{} {}",
                            "Location saved:".green().bold(),
                            saved.white().bold()
                        );
                        return ExitCode::SUCCESS;
                    }

                    Err(error) => {
                        eprintln!("{} {}", "Location error:".red().bold(), error);
                    }
                }

                return ExitCode::FAILURE;
            }

            "--all" => {
                show_stats = true;
                show_weather = true;
            }

            "--help" | "-h" => {
                print_usage();
                return ExitCode::SUCCESS;
            }

            _ => {
                println!("{}", "Unknown argument.".red().bold());
                print_usage();
                return ExitCode::from(EXIT_USAGE);
            }
        }
    }

    if show_stats {
        print_stats();
    }

    if show_stats && show_weather {
        println!();
    }

    if show_weather {
        let ok = match weather_city {
            Some(city) => weather::print_weather(&city),
            None => weather::print_weather_auto(),
        };

        if !ok {
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_width_handles_cyrillic_and_wide_chars() {
        assert_eq!(display_width("Moscow"), 6);
        assert_eq!(display_width("Москва"), 6);
        assert_eq!(display_width("東京"), 4);
    }

    #[test]
    fn pad_right_aligns_to_width() {
        assert_eq!(pad_right("abc", 6), "abc   ");
        assert_eq!(pad_right("abcdef", 3), "abcdef");
        assert_eq!(pad_right("天", 4), "天  ");
    }

    #[test]
    fn pad_center_aligns_to_width() {
        assert_eq!(pad_center("ab", 5), " ab  ");
        assert_eq!(pad_center("abc", 6), " abc  ");
        assert_eq!(pad_center("abcdef", 3), "abcdef");
    }

    #[test]
    fn clean_os_name_strips_linux_word() {
        assert_eq!(clean_os_name("Arch Linux"), "Arch");
        assert_eq!(clean_os_name("Fedora Linux"), "Fedora");
        assert_eq!(clean_os_name("Linux Mint"), "Mint");
        assert_eq!(clean_os_name("Ubuntu"), "Ubuntu");
        assert_eq!(clean_os_name("Windows"), "Windows");
        assert_eq!(clean_os_name("Darwin"), "macOS");
        assert_eq!(clean_os_name("Linux"), "Linux");
        assert_eq!(clean_os_name("Debian GNU/Linux"), "Debian GNU/Linux");
    }
}
