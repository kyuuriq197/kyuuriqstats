# kyuuriqstats (`KQSS`)

Консольная утилита для вывода системной информации и погоды. Python-порт (`kyuuriqstats.py`) работает без `pip`-зависимостей, рядом сохранена оригинальная версия на Rust.

[![Python](https://img.shields.io/badge/python-3.8%2B-3776AB?style=flat-square)](https://www.python.org/)
[![Rust](https://img.shields.io/badge/rust-cargo-DEA584?style=flat-square)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-22c55e?style=flat-square)](LICENSE)

## Вывод

```text
     ╭──────╮
     │ KQSS │
     ╰──────╯
╭─────────────────╮
│ OS      iOS     │
│ Shell   a-Shell │
│ WM      iOS     │
│ Uptime  22h 10m │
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

```sh
curl -fsSL https://raw.githubusercontent.com/kyuuriq197/kyuuriqstats/main/install.sh | sh
```

- **a-Shell / a-Shell mini (iOS):** если `kyuuriqstats` не подхватывается, запускай `python3 ~/Documents/bin/kyuuriqstats` или добавь `~/Documents/bin` в `PATH`:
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

## Rust-версия

```sh
cargo build --release
```

## Лицензия

MIT
