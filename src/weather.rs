use crate::pad_center;
use colored::Colorize;
use serde::Deserialize;
use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Deserialize)]
struct GeocodingResponse {
    results: Option<Vec<Location>>,
}

#[derive(Deserialize)]
struct Location {
    latitude: f64,
    longitude: f64,
    name: String,
    country: Option<String>,
}

#[derive(Deserialize)]
struct IpLocation {
    city: Option<String>,
}

#[derive(Deserialize)]
struct WeatherResponse {
    current: CurrentWeather,
}

#[derive(Deserialize)]
struct CurrentWeather {
    temperature_2m: f64,
    weather_code: u8,
}

struct Weather {
    location: String,
    country: Option<String>,
    temperature: f64,
    condition: &'static str,
}

fn config_dir() -> Result<PathBuf, Box<dyn Error>> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(dir).join("kyuuriqstats"));
    }

    #[cfg(windows)]
    if let Some(dir) = std::env::var_os("APPDATA").filter(|value| !value.is_empty()) {
        return Ok(PathBuf::from(dir).join("kyuuriqstats"));
    }

    for var in ["HOME", "USERPROFILE"] {
        if let Some(home) = std::env::var_os(var).filter(|value| !value.is_empty()) {
            return Ok(PathBuf::from(home).join(".config").join("kyuuriqstats"));
        }
    }

    Err("Could not determine the config directory".into())
}

fn location_file() -> Result<PathBuf, Box<dyn Error>> {
    let config_dir = config_dir()?;

    fs::create_dir_all(&config_dir)?;

    Ok(config_dir.join("location"))
}

fn http_client() -> Result<reqwest::blocking::Client, Box<dyn Error>> {
    let client = reqwest::blocking::Client::builder()
        .timeout(REQUEST_TIMEOUT)
        .connect_timeout(CONNECT_TIMEOUT)
        .user_agent(concat!("kyuuriqstats/", env!("CARGO_PKG_VERSION")))
        .build()?;

    Ok(client)
}

fn detect_language(text: &str) -> &'static str {
    if text.chars().any(|c| matches!(c, '\u{0400}'..='\u{04FF}')) {
        "ru"
    } else {
        "en"
    }
}

fn geocode(client: &reqwest::blocking::Client, city: &str) -> Result<Location, Box<dyn Error>> {
    let languages = if detect_language(city) == "ru" {
        ["ru", "en"]
    } else {
        ["en", "ru"]
    };

    for language in languages {
        let response = client
            .get("https://geocoding-api.open-meteo.com/v1/search")
            .query(&[
                ("name", city),
                ("count", "1"),
                ("language", language),
                ("format", "json"),
            ])
            .send()?
            .error_for_status()?
            .json::<GeocodingResponse>()?;

        if let Some(location) = response
            .results
            .and_then(|results| results.into_iter().next())
        {
            return Ok(location);
        }
    }

    Err(format!("City '{}' not found", city).into())
}

pub fn set_location(city: &str) -> Result<(), Box<dyn Error>> {
    let client = http_client()?;

    let location = geocode(&client, city)?;

    let file = location_file()?;

    fs::write(&file, &location.name)?;

    Ok(())
}

pub fn print_weather(city: &str) {
    match get_weather(city) {
        Ok(weather) => {
            let country = weather.country.as_deref().unwrap_or("Unknown");
            let temperature = format!("{:.1}°C", weather.temperature);

            let lines = [
                weather.location.as_str(),
                country,
                temperature.as_str(),
                weather.condition,
            ];

            let width = lines
                .iter()
                .map(|line| crate::display_width(line))
                .max()
                .unwrap_or(0)
                .max(12);

            let bar = "─".repeat(width);

            println!("{}", format!("  ╭{}╮", bar).blue());
            println!(
                "{}",
                format!("  │{}│", pad_center("Weather", width))
                    .blue()
                    .bold()
            );

            for line in lines {
                println!(
                    "{}{}{}",
                    "  │".blue(),
                    pad_center(line, width).white().bold(),
                    "│".blue()
                );
            }

            println!("{}", format!("  ╰{}╯", bar).blue());
        }

        Err(error) => {
            println!("{}", "   ╭─────────╮".blue());
            println!("{}", "   │ Weather │".blue().bold());
            println!("{}", "   │  Error  │".red().bold());
            println!("{}", "   ╰─────────╯".blue());

            eprintln!("Weather error: {}", error);
        }
    }
}

pub fn print_weather_auto() {
    match get_saved_location() {
        Ok(Some(city)) => {
            print_weather(&city);
        }

        Ok(None) => match get_ip_location() {
            Ok(city) => print_weather(&city),

            Err(error) => {
                println!("{}", "   ╭──────────────╮".blue());
                println!("{}", "   │   Location   │".blue().bold());
                println!("{}", "   │    Error     │".red().bold());
                println!("{}", "   ╰──────────────╯".blue());

                eprintln!("Location error: {}", error);
            }
        },

        Err(error) => {
            eprintln!("Location file error: {}", error);
        }
    }
}

fn get_saved_location() -> Result<Option<String>, Box<dyn Error>> {
    let file = location_file()?;

    if !file.exists() {
        return Ok(None);
    }

    let city = fs::read_to_string(file)?;
    let city = city.trim();

    if city.is_empty() {
        return Ok(None);
    }

    Ok(Some(city.to_string()))
}

fn get_ip_location() -> Result<String, Box<dyn Error>> {
    let client = http_client()?;
    let endpoints = ["https://ipapi.co/json/", "https://ipinfo.io/json"];
    let mut last_error: Option<Box<dyn Error>> = None;

    for url in endpoints {
        let response = client
            .get(url)
            .send()
            .and_then(reqwest::blocking::Response::error_for_status);

        match response {
            Ok(response) => match response.json::<IpLocation>() {
                Ok(location) => match location.city.filter(|city| !city.trim().is_empty()) {
                    Some(city) => return Ok(city),
                    None => last_error = Some("Could not determine city from IP".into()),
                },
                Err(error) => last_error = Some(Box::new(error)),
            },
            Err(error) => last_error = Some(Box::new(error)),
        }
    }

    Err(last_error.unwrap_or_else(|| "Could not determine city from IP".into()))
}

fn get_weather(city: &str) -> Result<Weather, Box<dyn Error>> {
    let client = http_client()?;

    let location = geocode(&client, city)?;

    let weather = client
        .get("https://api.open-meteo.com/v1/forecast")
        .query(&[
            ("latitude", location.latitude.to_string()),
            ("longitude", location.longitude.to_string()),
            ("current", "temperature_2m,weather_code".to_string()),
            ("timezone", "auto".to_string()),
        ])
        .send()?
        .error_for_status()?
        .json::<WeatherResponse>()?;

    Ok(Weather {
        location: location.name,
        country: location.country,
        temperature: weather.current.temperature_2m,
        condition: weather_condition(weather.current.weather_code),
    })
}

fn weather_condition(code: u8) -> &'static str {
    match code {
        0 => "Sunny",
        1..=3 => "Cloudy",
        45 | 48 => "Foggy",
        51..=57 => "Drizzle",
        61..=67 => "Rain",
        71..=77 => "Snow",
        80..=82 => "Rain",
        85 | 86 => "Snow",
        95 | 96 | 99 => "Storm",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weather_condition_maps_codes() {
        assert_eq!(weather_condition(0), "Sunny");
        assert_eq!(weather_condition(1), "Cloudy");
        assert_eq!(weather_condition(3), "Cloudy");
        assert_eq!(weather_condition(45), "Foggy");
        assert_eq!(weather_condition(48), "Foggy");
        assert_eq!(weather_condition(55), "Drizzle");
        assert_eq!(weather_condition(63), "Rain");
        assert_eq!(weather_condition(73), "Snow");
        assert_eq!(weather_condition(81), "Rain");
        assert_eq!(weather_condition(86), "Snow");
        assert_eq!(weather_condition(95), "Storm");
        assert_eq!(weather_condition(99), "Storm");
        assert_eq!(weather_condition(42), "Unknown");
    }

    #[test]
    fn detect_language_handles_cyrillic_and_latin() {
        assert_eq!(detect_language("Москва"), "ru");
        assert_eq!(detect_language("Люберцы"), "ru");
        assert_eq!(detect_language("Moscow"), "en");
        assert_eq!(detect_language("Tokyo"), "en");
    }
}
