# kyuuriqstats (`KQSS`)

Консольная утилита для вывода системной информации и погоды. Готовые сборки лежат в GitHub Releases, рядом есть Python-порт (`kyuuriqstats.py`) без `pip`-зависимостей и исходники на Rust.

[![Releases](https://img.shields.io/github/v/release/kyuuriq197/kyuuriqstats?style=flat-square)](https://github.com/kyuuriq197/kyuuriqstats/releases)
[![Python](https://img.shields.io/badge/python-3.8%2B-3776AB?style=flat-square)](https://www.python.org/)
[![License](https://img.shields.io/badge/license-MIT-22c55e?style=flat-square)](LICENSE)

## Вывод

```text
     ╭──────╮
     │ KQSS │
     ╰──────╯
╭─────────────────╮
│ OS      iOS     │
│ Shell   a-Shell │
│ WM      Unknown │
│ Uptime  2h 10m  │
╰─────────────────╯

  ╭────────────╮
  │  Weather   │
  │  Helsinki  │
  │  Finland   │
  │   4.2°C    │
  │   Cloudy   │
  ╰────────────╯
```

## Установка

### Готовые релизы (рекомендуется)

Скачай нужный файл со страницы [Releases](https://github.com/kyuuriq197/kyuuriqstats/releases):

- **Windows:** скачай `.exe` и запусти в PowerShell / CMD (`kyuuriqstats.exe`).
- **Linux:** скачай архив/файл из релиза, при необходимости дай права на запуск (`chmod +x kyuuriqstats`) и запускай `./kyuuriqstats` (или перенеси в `~/.local/bin`).

### macOS / Termux / a-Shell (Python-установщик)

```sh
curl -fsSL https://raw.githubusercontent.com/kyuuriq197/kyuuriqstats/main/install.sh | sh
```

- **macOS:** скрипт ставит в `~/.local/bin/kyuuriqstats`.
- **a-Shell / a-Shell mini (iOS):** если `kyuuriqstats` не найден, запускай `python3 ~/Documents/bin/kyuuriqstats` или добавь `~/Documents/bin` в `PATH`:
  ```sh
  echo 'export PATH="$HOME/Documents/bin:$PATH"' >> ~/.bashrc
  ```
- **Termux (Android):** сначала поставь `pkg install -y python curl`, затем запусти установщик выше.

## Использование

| Команда | Описание |
| :--- | :--- |
| `kyuuriqstats` | Система и погода |
| `kyuuriqstats --stats` | Только системная информация |
| `kyuuriqstats --weather [city]` | Погода (авто или по городу) |
| `kyuuriqstats --set-location <city>` | Сохранить город |
| `kyuuriqstats --all` | Полный вывод |

## Сборка из исходников (Rust)

```sh
cargo build --release
```

## Лицензия

MIT
