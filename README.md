# Sitting Timer

A desktop sit/stand timer built with Rust and egui, designed to help you maintain a healthy desk routine by alternating between sitting and standing.

## Screenshots

![Sitting Timer - Settings](docs/images/001.png)

*Settings panel with theme/language selectors and toggle switches.*

![Sitting Timer - Standing Phase](docs/images/002.png)

*Standing phase with green progress ring and countdown.*

## Features

- **Sit/Stand Cycling** — Alternates between configurable sit and stand durations
- **Circular Progress Ring** — Visual countdown with phase indicator
- **Dark/Light Theme** — Switchable themes with custom toggle switches, persisted across sessions
- **Internationalization** — English and Chinese (中文) language support
- **48-Hour History** — Local history log with popup viewer
- **Settings Persistence** — All settings saved to disk automatically
- **Adjust Timer** — Add or subtract minutes while timer is running
- **Auto Start** — Optionally auto-start next phase when current completes
- **Recovery Mode** — Restore timer state if app is reopened quickly
- **Test Sound** — Verify audio notification works
- **Custom Window Icon**

## Project Structure

```
src/
├── main.rs              # App entry point and main loop
├── theme.rs             # Light/dark theme + custom switch widget
├── font.rs              # CJK font loading
├── i18n.rs              # Internationalization (En/Zh)
├── core/
│   ├── settings.rs      # Settings data model + JSON persistence
│   ├── timer.rs         # Timer state machine (sit/stand phases)
│   └── history.rs       # 48-hour history log + persistence
└── ui/
    ├── timer_panel.rs   # Circular progress ring + controls
    ├── settings_panel.rs # Settings panel with theme/language selectors
    └── history_panel.rs  # History popup window
```

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) 1.75+

## Build

```powershell
# Debug build
.\build.ps1 -Configuration Debug

# Release build (optimized, smaller binary)
.\build.ps1
```

Output will be in the `dist/` directory.

## Usage

```powershell
.\dist\sitting_timer.exe
```

1. Configure sit/stand durations in Settings
2. Select your preferred theme and language
3. Click **Start** to begin the timer
4. Use **Pause**, **Skip sitting/standing**, or **Reset** as needed
5. Click **View History** to review past sessions
6. Click **Test Sound** to verify audio notifications work
