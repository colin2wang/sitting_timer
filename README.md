# Sitting Timer

A desktop countdown timer built with Rust and egui, designed to remind you to take breaks from sitting.

## Screenshot

![Sitting Timer](docs/images/001.png)

## Features

- Configurable countdown timer (minutes, seconds)
- Loop or single-run reminder mode
- Visual alert when time is up
- Custom window icon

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

1. Set your desired countdown time (minutes and seconds)
2. Choose loop or single-run mode
3. Click Start
4. When the timer ends, a reminder will appear
