#!/usr/bin/env python3
"""
kyuuriqstats (Python port)
Works on a-Shell / a-Shell mini (iOS), Termux (Android), Linux, macOS, and Windows.
Zero external pip dependencies (standard library only).
"""

from __future__ import annotations

import json
import os
import platform
import sys
import time
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Optional, Tuple

VERSION = "0.2.6"
REQUEST_TIMEOUT = 10
USER_AGENT = f"kyuuriqstats/{VERSION}"


# ---------- ANSI colors ----------

class Color:
    RESET = "\033[0m"
    BOLD = "\033[1m"
    BLUE = "\033[34m"
    WHITE = "\033[37m"
    GREEN = "\033[32m"
    RED = "\033[31m"


def style(text: str, *codes: str) -> str:
    if not sys.stdout.isatty():
        return text
    return f"{''.join(codes)}{text}{Color.RESET}"


# ---------- Unicode display width & padding ----------

def char_width(ch: str) -> int:
    if unicodedata.combining(ch):
        return 0
    if unicodedata.east_asian_width(ch) in ("W", "F"):
        return 2
    return 1


def display_width(text: str) -> int:
    return sum(char_width(ch) for ch in text)


def pad_right(text: str, width: int) -> str:
    current = display_width(text)
    if current >= width:
        return text
    return text + " " * (width - current)


def pad_center(text: str, width: int) -> str:
    current = display_width(text)
    if current >= width:
        return text
    padding = width - current
    left = padding // 2
    right = padding - left
    return (" " * left) + text + (" " * right)


# ---------- Config & HTTP helpers ----------

def config_dir() -> Path:
    xdg = os.environ.get("XDG_CONFIG_HOME", "").strip()
    if xdg:
        return Path(xdg) / "kyuuriqstats"

    if os.name == "nt":
        appdata = os.environ.get("APPDATA", "").strip()
        if appdata:
            return Path(appdata) / "kyuuriqstats"

    for var in ("HOME", "USERPROFILE"):
        home = os.environ.get(var, "").strip()
        if home:
            return Path(home) / ".config" / "kyuuriqstats"

    raise RuntimeError("Could not determine the config directory")


def setup_console() -> None:
    # Redirected output may use an encoding without box-drawing characters.
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8")

    # Old Windows consoles print raw escape codes unless VT processing is on.
    if os.name == "nt":
        import ctypes

        kernel32 = ctypes.windll.kernel32
        handle = kernel32.GetStdHandle(-11)  # STD_OUTPUT_HANDLE
        mode = ctypes.c_ulong()
        if kernel32.GetConsoleMode(handle, ctypes.byref(mode)):
            kernel32.SetConsoleMode(handle, mode.value | 0x0004)


def location_file() -> Path:
    cfg = config_dir()
    cfg.mkdir(parents=True, exist_ok=True)
    return cfg / "location"


def http_get_json(url: str, params: Optional[dict[str, str]] = None) -> dict:
    if params:
        query = urllib.parse.urlencode(params)
        url = f"{url}?{query}"

    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(req, timeout=REQUEST_TIMEOUT) as resp:
        raw = resp.read().decode("utf-8")
        return json.loads(raw)


# ---------- Weather module ----------

def detect_language(text: str) -> str:
    for ch in text:
        if "\u0400" <= ch <= "\u04FF":
            return "ru"
    return "en"


def weather_condition(code: int) -> str:
    if code == 0:
        return "Sunny"
    if 1 <= code <= 3:
        return "Cloudy"
    if code in (45, 48):
        return "Foggy"
    if 51 <= code <= 57:
        return "Drizzle"
    if 61 <= code <= 67 or 80 <= code <= 82:
        return "Rain"
    if 71 <= code <= 77 or code in (85, 86):
        return "Snow"
    if code in (95, 96, 99):
        return "Storm"
    return "Unknown"


def geocode(city: str) -> dict:
    languages = ("ru", "en") if detect_language(city) == "ru" else ("en", "ru")

    for lang in languages:
        data = http_get_json(
            "https://geocoding-api.open-meteo.com/v1/search",
            {
                "name": city,
                "count": "1",
                "language": lang,
                "format": "json",
            },
        )
        results = data.get("results") or []
        if results:
            return results[0]

    raise RuntimeError(f"City '{city}' not found")


def format_location(loc: dict) -> str:
    """File format: name, country, latitude, longitude, one per line."""
    return f"{loc['name']}\n{loc.get('country') or ''}\n{loc['latitude']}\n{loc['longitude']}\n"


def parse_location(text: str) -> Optional[dict]:
    lines = [line.strip() for line in text.splitlines()]
    if not lines or not lines[0]:
        return None
    loc = {"name": lines[0]}
    try:
        loc.update(country=lines[1], latitude=float(lines[2]), longitude=float(lines[3]))
    except (IndexError, ValueError):
        return {"name": lines[0]}  # old one-line format
    return loc


def get_saved_location() -> Optional[dict]:
    file = location_file()
    if not file.exists():
        return None
    return parse_location(file.read_text(encoding="utf-8"))


def set_location(city: str) -> str:
    """Saves the location and returns a label describing what was found."""
    loc = geocode(city)
    loc["name"] = loc.get("name") or city
    location_file().write_text(format_location(loc), encoding="utf-8")
    country = loc.get("country")
    return f"{loc['name']}, {country}" if country else loc["name"]


def ip_place(data: dict) -> Optional[dict]:
    name = (data.get("city") or "").strip()
    if not name:
        return None
    try:
        if data.get("latitude") is not None and data.get("longitude") is not None:
            latitude, longitude = data["latitude"], data["longitude"]
        else:
            latitude, longitude = data["loc"].split(",")
        return {
            "name": name,
            "country": data.get("country_name") or data.get("country"),
            "latitude": float(latitude),
            "longitude": float(longitude),
        }
    except (KeyError, ValueError, TypeError, AttributeError):
        return {"name": name}


def get_ip_location() -> dict:
    endpoints = ("https://ipapi.co/json/", "https://ipinfo.io/json")
    last_error: Optional[Exception] = None

    for url in endpoints:
        try:
            place = ip_place(http_get_json(url))
            if place:
                return place
            last_error = RuntimeError("Could not determine city from IP")
        except (urllib.error.URLError, json.JSONDecodeError, TimeoutError, OSError) as exc:
            last_error = exc

    raise last_error or RuntimeError("Could not determine city from IP")


def get_weather(place: dict) -> dict:
    loc = place if "latitude" in place else geocode(place["name"])
    data = http_get_json(
        "https://api.open-meteo.com/v1/forecast",
        {
            "latitude": str(loc["latitude"]),
            "longitude": str(loc["longitude"]),
            "current": "temperature_2m,weather_code",
            "timezone": "auto",
        },
    )
    current = data["current"]
    return {
        "location": loc.get("name", place["name"]),
        "country": loc.get("country") or "Unknown",
        "temperature": float(current["temperature_2m"]),
        "condition": weather_condition(int(current["weather_code"])),
    }


def print_weather(city: str) -> bool:
    return print_place({"name": city})


def print_place(place: dict) -> bool:
    try:
        weather = get_weather(place)
        temperature = f"{weather['temperature']:.1f}°C"
        lines = [
            weather["location"],
            weather["country"],
            temperature,
            weather["condition"],
        ]
        width = max((display_width(line) for line in lines), default=0)
        width = max(width, 12)
        bar = "─" * width

        print(style(f"  ╭{bar}╮", Color.BLUE))
        print(style(f"  │{pad_center('Weather', width)}│", Color.BLUE, Color.BOLD))
        for line in lines:
            print(
                style("  │", Color.BLUE)
                + style(pad_center(line, width), Color.WHITE, Color.BOLD)
                + style("│", Color.BLUE)
            )
        print(style(f"  ╰{bar}╯", Color.BLUE))
        return True
    except Exception as exc:
        print(style("   ╭─────────╮", Color.BLUE))
        print(style("   │ Weather │", Color.BLUE, Color.BOLD))
        print(style("   │  Error  │", Color.RED, Color.BOLD))
        print(style("   ╰─────────╯", Color.BLUE))
        print(f"Weather error: {exc}", file=sys.stderr)
        return False


def print_weather_auto() -> bool:
    try:
        saved = get_saved_location()
        if saved:
            return print_place(saved)
    except Exception as exc:
        print(f"Location file error: {exc}", file=sys.stderr)
        return False

    try:
        return print_place(get_ip_location())
    except Exception as exc:
        print(style("   ╭──────────────╮", Color.BLUE))
        print(style("   │   Location   │", Color.BLUE, Color.BOLD))
        print(style("   │    Error     │", Color.RED, Color.BOLD))
        print(style("   ╰──────────────╯", Color.BLUE))
        print(f"Location error: {exc}", file=sys.stderr)
        return False


# ---------- System stats ----------

def is_termux() -> bool:
    return bool(os.environ.get("TERMUX_VERSION")) or "com.termux" in os.environ.get("PREFIX", "")


def is_ashell() -> bool:
    return (
        platform.system() == "Darwin" and platform.machine().startswith(("iPhone", "iPad"))
    ) or "a-Shell" in os.environ.get("HOME", "")


def get_os_name() -> str:
    if is_termux():
        return "Android (Termux)"
    if is_ashell():
        return "iOS (a-Shell)"

    system = platform.system()
    if system == "Linux":
        os_release = Path("/etc/os-release")
        if os_release.exists():
            try:
                for line in os_release.read_text(encoding="utf-8").splitlines():
                    if line.startswith("PRETTY_NAME="):
                        name = line.split("=", 1)[1].strip().strip('"')
                        return clean_os_name(name)
            except OSError:
                pass
        return "Linux"
    if system == "Darwin":
        return "macOS"
    if system == "Windows":
        return "Windows"
    return system or "Unknown"


def clean_os_name(name: str) -> str:
    name = name.strip()
    if name.startswith("Linux "):
        name = name[len("Linux "):]
    if name.endswith(" Linux"):
        name = name[: -len(" Linux")]
    return name.strip()


def get_shell() -> str:
    if is_ashell():
        return "a-Shell"
    shell = os.environ.get("SHELL", "").strip() or os.environ.get("COMSPEC", "").strip()
    if shell:
        return Path(shell).stem or shell
    return "Unknown"


def get_desktop_environment() -> str:
    for var in ("XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP", "DESKTOP_SESSION"):
        val = os.environ.get(var, "").strip()
        if val:
            return val
    if is_termux():
        return "Termux"
    if is_ashell():
        return "iOS"
    if os.name == "nt":
        return "DWM"
    return "Unknown"


def get_uptime() -> str:
    seconds: Optional[int] = None

    # Works on Linux and Termux (when /proc/uptime is readable)
    proc_uptime = Path("/proc/uptime")
    if proc_uptime.exists():
        try:
            first = proc_uptime.read_text(encoding="utf-8").split()[0]
            seconds = int(float(first))
        except (OSError, ValueError, IndexError):
            seconds = None

    # Fallback using monotonic clock (may reflect process/boot depending on OS)
    if seconds is None:
        try:
            seconds = int(time.monotonic())
        except Exception:
            return "Unknown"

    days = seconds // 86_400
    hours = (seconds % 86_400) // 3_600
    minutes = (seconds % 3_600) // 60

    if days > 0:
        return f"{days}d {hours}h {minutes}m"
    return f"{hours}h {minutes}m"


def print_stats() -> None:
    rows: list[Tuple[str, str]] = [
        ("OS", get_os_name()),
        ("Shell", get_shell()),
        ("WM", get_desktop_environment()),
        ("Uptime", get_uptime()),
    ]

    label_width = max(display_width(label) for label, _ in rows)
    value_width = max(display_width(value) for _, value in rows)
    bar = "─" * (label_width + value_width + 4)

    print(style("     ╭──────╮", Color.BLUE))
    print(
        style("     │ ", Color.BLUE)
        + style("KQ", Color.WHITE, Color.BOLD)
        + style("SS", Color.BLUE, Color.BOLD)
        + style(" │", Color.BLUE)
    )
    print(style("     ╰──────╯", Color.BLUE))

    print(style(f"╭{bar}╮", Color.BLUE))
    for label, value in rows:
        print(
            style("│ ", Color.BLUE)
            + style(pad_right(label, label_width), Color.WHITE, Color.BOLD)
            + style("  ", Color.BLUE)
            + style(pad_right(value, value_width), Color.BLUE, Color.BOLD)
            + style(" │", Color.BLUE)
        )
    print(style(f"╰{bar}╯", Color.BLUE))


def print_usage() -> None:
    print()
    print(style("Usage:", Color.WHITE, Color.BOLD))
    print("  kyuuriqstats")
    print("  kyuuriqstats --stats")
    print("  kyuuriqstats --weather")
    print("  kyuuriqstats --weather <city>")
    print("  kyuuriqstats --set-location <city>")
    print("  kyuuriqstats --all")


# ---------- CLI entry point ----------

def main() -> int:
    setup_console()
    args = sys.argv[1:]
    show_stats = True
    show_weather = True
    weather_city: Optional[str] = None

    if args:
        flag = args[0]
        if flag == "--stats":
            show_stats = True
            show_weather = False
        elif flag == "--weather":
            show_stats = False
            show_weather = True
            if len(args) > 1:
                weather_city = " ".join(args[1:])
        elif flag == "--set-location":
            if len(args) < 2:
                print(style("Error: city is required.", Color.RED, Color.BOLD), file=sys.stderr)
                print()
                print("Example:")
                print("  kyuuriqstats --set-location Люберцы")
                return 2
            city = " ".join(args[1:])
            try:
                saved_name = set_location(city)
                print(
                    style("Location saved:", Color.GREEN, Color.BOLD),
                    style(saved_name, Color.WHITE, Color.BOLD),
                )
            except Exception as exc:
                print(style("Location error:", Color.RED, Color.BOLD), exc, file=sys.stderr)
                return 1
            return 0
        elif flag == "--all":
            show_stats = True
            show_weather = True
        elif flag in ("--help", "-h"):
            print_usage()
            return 0
        else:
            print(style("Unknown argument.", Color.RED, Color.BOLD))
            print_usage()
            return 2

    if show_stats:
        print_stats()

    if show_stats and show_weather:
        print()

    if show_weather:
        ok = print_weather(weather_city) if weather_city else print_weather_auto()
        if not ok:
            return 1

    return 0


if __name__ == "__main__":
    sys.exit(main())
