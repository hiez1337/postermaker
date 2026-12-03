# PosterMaker

<div align="center">
  <img src="src-tauri/icons/128x128.png" width="68" height="68" alt="Иконка PosterMaker" />

  <p><strong>Разбивка изображений на листы (A4, A3, Letter и другие) с линиями разреза, метками совмещения и нумерацией для склейки постеров.</strong></p>

  <img src="docs/screenshots/workspace.png" width="100%" alt="Рабочая область PosterMaker в тёмной теме" />

  <br />
  <br />

  [![Скачать](https://img.shields.io/badge/Скачать-Windows_x64_ZIP-1b4ed8?logo=windows11&logoColor=white)](https://github.com/hiez1337/postermaker/releases/latest)
  [![Релиз](https://img.shields.io/github/v/release/hiez1337/postermaker?label=Release&color=346bf1)](https://github.com/hiez1337/postermaker/releases/latest)
  [![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white)](https://v2.tauri.app/)
  [![React](https://img.shields.io/badge/React-18-61DAFB?logo=react&logoColor=black)](https://react.dev/)
  [![Rust](https://img.shields.io/badge/Rust-Edition_2021-DEA584?logo=rust&logoColor=black)](https://www.rust-lang.org/)
  [![Windows CI](https://github.com/hiez1337/postermaker/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/hiez1337/postermaker/actions/workflows/ci.yml)
  [![Лицензия](https://img.shields.io/badge/License-MIT-555.svg)](LICENSE)

  <br />

  **Русский** · [История изменений](CHANGELOG.md) · [Политика безопасности](SECURITY.md) · [Последний релиз](https://github.com/hiez1337/postermaker/releases/latest)
</div>

---

## Обзор

PosterMaker делит одно изображение на отдельные листы для печати на обычном принтере и последующей склейки в большой постер. Ядро написано на Rust, интерфейс собран на Tauri 2, React и Tailwind CSS (тёмная плоская тема в духе T3 Code, поддерживается и светлая тема).

- Вся математика (раскладка, перекрытия, режимы Fit/Fill/Stretch, координаты разметки) живёт в `poster-core` и считается в миллиметрах. Интерфейс получает готовый «пакет» (`LayoutBundle`) и только рисует его, поэтому предпросмотр на экране, листы PNG и страницы PDF совпадают между собой.
- Приложение открывает JPG, PNG, BMP, WEBP, TIFF и GIF, учитывает EXIF-ориентацию и заливает прозрачность белым фоном, чтобы на печати не вылезали чёрные области.
- Бумага задаётся из пресетов (A5, A4, A3, A2, A1, Letter, Legal) или произвольным размером в книжной и альбомной ориентации.
- На листы можно вывести линии разреза, метки совмещения (`cross`, `corner`, `circle`, `none`) и номера листов векторным штриховым шрифтом без зависимости от системных шрифтов.
- Настройки сохраняются как пресеты или файлы проекта (`.json`) со ссылкой на исходное изображение.
- Для пакетной работы и скриптов есть консольная утилита `postermaker-cli`.

<details>
<summary>Дополнительные скриншоты: светлая тема и командная палитра</summary>

<br />

Светлая тема интерфейса
![Светлая тема PosterMaker](docs/screenshots/light.png)

Командная палитра (`Ctrl+K`)
![Командная палитра PosterMaker](docs/screenshots/palette.png)

</details>

---

## Как устроена раскладка и экспорт

- Печатная область листа равна размеру бумаги за вычетом поля (`margin`). Соседние листы перекрываются на величину `overlap`.
- Шаг сетки равен печатной области минус перекрытие. Число листов берётся минимальным, при котором постер покрыт целиком.
- Для каждого листа из исходника вырезается нужный фрагмент (crop), поэтому расход памяти на лист не зависит от размера постера.
- Экспорт в PDF записывает фрагменты как JPEG, а линии разреза, метки и цифры — как векторные примитивы. Экспорт в PNG сохраняет отдельные файлы `имя_page_РЯД_СТОЛБЕЦ.png` с записанным DPI. Листы рендерятся параллельно с поддержкой отмены.

---

## Архитектура проекта

```text
postermaker/
├── crates/
│   ├── poster-core/   # Ядро без GUI: настройки, раскладка, разметка, рендер, PNG/PDF, проекты
│   └── poster-cli/    # Консольная версия (postermaker-cli) для пакетной обработки
├── src-tauri/         # Оболочка Tauri 2: команды, фоновый экспорт, события прогресса
└── ui/                # Интерфейс на React + Tailwind + zustand + cmdk
```

---

## Горячие клавиши

| Клавиши | Действие |
|---|---|
| `Ctrl+K` | Командная палитра (можно ввести размер, например `60x90`) |
| `Ctrl+O` / `Ctrl+S` / `Ctrl+Shift+S` | Открыть изображение / сохранить проект / сохранить как |
| `Ctrl+E` / `Ctrl+Shift+E` | Экспорт PDF / PNG |
| `Ctrl+Z` / `Ctrl+Shift+Z` | Отмена / повтор |
| `Ctrl+M` | Просмотр без разметки |
| `Ctrl+0`, `Ctrl+=`, `Ctrl+−` | Вписать в окно, приблизить, отдалить |
| Колесо мыши, пробел + перетаскивание | Масштаб, сдвиг |

---

## Консольная версия

Бинарный файл `postermaker-cli.exe` из релиза (или запуск через `cargo run`) подходит для пакетной обработки и расчёта сетки без GUI:

```powershell
# Экспорт в многостраничный PDF
.\postermaker-cli.exe photo.jpg --size 60x90cm --paper a4 --overlap 8 -o poster.pdf

# Экспорт отдельных PNG-листов в папку с круглыми метками совмещения
.\postermaker-cli.exe photo.jpg --size 50x70cm --marks circle -o листы/

# Только раскладка без сохранения файлов
.\postermaker-cli.exe photo.jpg --size 50x70cm --info
```

Тот же вызов из исходников:

```powershell
cargo run --release -p poster-cli -- photo.jpg --size 60x90cm --paper a4 --overlap 8 -o poster.pdf
cargo run --release -p poster-cli -- photo.jpg --size 50x70cm --marks circle -o листы/
cargo run --release -p poster-cli -- photo.jpg --size 50x70cm --info
```

---

## Быстрый старт и сборка (Windows)

### Портативный архив или Scoop

1. Скачайте архив `windows-x64` из [последнего релиза](https://github.com/hiez1337/postermaker/releases/latest) или установите через Scoop:
   ```powershell
   scoop install https://raw.githubusercontent.com/hiez1337/postermaker/main/packaging/scoop/postermaker.json
   ```
2. Распакуйте архив и запустите `postermaker.exe` (рядом лежит `postermaker-cli.exe`).

### Сборка из исходников

Нужно один раз установить:

1. [Rust](https://rustup.rs) (toolchain `stable-msvc`) и **Visual Studio Build Tools** с компонентом «Разработка классических приложений на C++».
2. [Node.js](https://nodejs.org) 20+.
3. WebView2 (на Windows 10 и 11 обычно уже есть).

Первая сборка занимает несколько минут, пока компилируются зависимости.

```powershell
npm install            # Tauri CLI
npm run setup          # зависимости интерфейса (ui/)
npm run dev            # запуск в режиме разработки
npm run build          # установщик в src-tauri/target/release/bundle
```

Проверка кода и тесты ядра:

```powershell
.\scripts\check.ps1
cargo test -p poster-core
```

---

<div align="center">
  <sub>Распространяется под лицензией <a href="LICENSE">MIT</a></sub>
</div>
