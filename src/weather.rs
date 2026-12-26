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
    // ipapi.co
    latitude: Option<f64>,
    longitude: Option<f64>,
    country_name: Option<String>,
    // ipinfo.io: "lat,lon" and a country code
    loc: Option<String>,
    country: Option<String>,
}

/// Either exact coordinates, or only a city name that still has to be geocoded
/// (old config files and IP services without coordinates).
enum Place {
    Exact(Location),
    Name(String),
}

fn ip_place(ip: IpLocation) -> Option<Place> {
    let name = ip.city.filter(|city| !city.trim().is_empty())?;

    let coordinates = ip.latitude.zip(ip.longitude).or_else(|| {
        let (lat, lon) = ip.loc.as_deref()?.split_once(',')?;
        Some((lat.trim().parse().ok()?, lon.trim().parse().ok()?))
    });

    Some(match coordinates {
        Some((latitude, longitude)) => Place::Exact(Location {
            latitude,
            longitude,
            name,
            country: ip.country_name.or(ip.country),
        }),
        None => Place::Name(name),
    })
}

/// File format: name, country, latitude, longitude, one per line.
fn format_location(location: &Location) -> String {
    format!(
        "{}\n{}\n{}\n{}\n",
        location.name,
        location.country.as_deref().unwrap_or(""),
        location.latitude,
        location.longitude
    )
}

fn parse_location(text: &str) -> Option<Place> {
    let mut lines = text.lines().map(str::trim);
    let name = lines.next().filter(|name| !name.is_empty())?.to_string();
    let country = lines.next().filter(|country| !country.is_empty());
    let latitude = lines.next().and_then(|value| value.parse().ok());
    let longitude = lines.next().and_then(|value| value.parse().ok());

    Some(match latitude.zip(longitude) {
        Some((latitude, longitude)) => Place::Exact(Location {
            latitude,
            longitude,
            name,
            country: country.map(str::to_string),
        }),
        None => Place::Name(name),
    })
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

/// Saves the location and returns a label describing what was found.
pub fn set_location(city: &str) -> Result<String, Box<dyn Error>> {
    let client = http_client()?;

    let location = geocode(&client, city)?;

    let file = location_file()?;

    fs::write(&file, format_location(&location))?;

    Ok(match &location.country {
        Some(country) => format!("{}, {}", location.name, country),
        None => location.name,
    })
}

/// Returns `false` if the weather could not be shown.
pub fn print_weather(city: &str) -> bool {
    print_place(Place::Name(city.to_string()))
}

fn print_place(place: Place) -> bool {
    match get_weather(place) {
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
            true
        }

        Err(error) => {
            println!("{}", "   ╭─────────╮".blue());
            println!("{}", "   │ Weather │".blue().bold());
            println!("{}", "   │  Error  │".red().bold());
            println!("{}", "   ╰─────────╯".blue());

            eprintln!("Weather error: {}", error);
            false
        }
    }
}

pub fn print_weather_auto() -> bool {
    match get_saved_location() {
        Ok(Some(place)) => print_place(place),

        Ok(None) => match get_ip_location() {
            Ok(place) => print_place(place),

            Err(error) => {
                println!("{}", "   ╭──────────────╮".blue());
                println!("{}", "   │   Location   │".blue().bold());
                println!("{}", "   │    Error     │".red().bold());
                println!("{}", "   ╰──────────────╯".blue());

                eprintln!("Location error: {}", error);
                false
            }
        },

        Err(error) => {
            eprintln!("Location file error: {}", error);
            false
        }
    }
}

fn get_saved_location() -> Result<Option<Place>, Box<dyn Error>> {
    let file = location_file()?;

    if !file.exists() {
        return Ok(None);
    }

    Ok(parse_location(&fs::read_to_string(file)?))
}

fn get_ip_location() -> Result<Place, Box<dyn Error>> {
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
                Ok(location) => match ip_place(location) {
                    Some(place) => return Ok(place),
                    None => last_error = Some("Could not determine city from IP".into()),
                },
                Err(error) => last_error = Some(Box::new(error)),
            },
            Err(error) => last_error = Some(Box::new(error)),
        }
    }

    Err(last_error.unwrap_or_else(|| "Could not determine city from IP".into()))
}

fn get_weather(place: Place) -> Result<Weather, Box<dyn Error>> {
    let client = http_client()?;

    let location = match place {
        Place::Exact(location) => location,
        Place::Name(city) => geocode(&client, &city)?,
    };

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
    fn saved_location_keeps_coordinates() {
        let saved = format_location(&Location {
            latitude: 39.8,
            longitude: -89.64,
            name: "Springfield".to_string(),
            country: Some("United States".to_string()),
        });

        let Some(Place::Exact(location)) = parse_location(&saved) else {
            panic!("expected exact location");
        };
        assert_eq!((location.latitude, location.longitude), (39.8, -89.64));
        assert_eq!(location.country.as_deref(), Some("United States"));
    }

    #[test]
    fn old_location_file_is_still_read() {
        assert!(matches!(parse_location("Люберцы"), Some(Place::Name(n)) if n == "Люберцы"));
        assert!(parse_location("  \n").is_none());
    }

    #[test]
    fn ipinfo_coordinates_are_used() {
        let ip = ipinfo_reply("10.5, 20.25");
        assert!(matches!(ip_place(ip), Some(Place::Exact(l)) if l.longitude == 20.25));
    }

    fn ipinfo_reply(loc: &str) -> IpLocation {
        IpLocation {
            city: Some("X".to_string()),
            latitude: None,
            longitude: None,
            country_name: None,
            loc: Some(loc.to_string()),
            country: None,
        }
    }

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
