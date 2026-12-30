# Moniknator Rust 2.0.4

A native Windows dashboard for compatible 480 × 320 RGB565 USB LCDs (VID 1A86, PID 5722). An independent Rust implementation of [Moniknator Python](https://github.com/ProstoDaniil/moniknator), with a visual layout editor and optional hardware monitoring. The original Python project remains available separately.

[Русский README](README.ru.md) · [Download release](https://github.com/ProstoDaniil/moniknator-rust/releases/latest)

## Physical display

![Moniknator Rust on a real USB LCD, photographed by the project owner](docs/hardware-photo.jpg)

Actual hardware, not a render. This 2.0 dashboard shows the date, weekday, weather, CPU, GPU and RAM with four independently selected large segments.

## Visual editor and themes

| Visual designer (simulated values) | Windows CPU source (simulated values) |
| --- | --- |
| ![Editor](docs/ui-smoke-grid.png) | ![Connection options](docs/ui-smoke-windows-cpu.png) |
| Presets | Card outlines |
| ![Presets](docs/ui-smoke-presets.png) | ![Outlines](docs/ui-smoke-outlines.png) |

![480 × 320 demonstration with four segments](docs/wide-windows-cpu.png)

## Features

- Native Rust application; 49 widget types, 7 combined dashboards, selectable four-field metrics, multiple named pages with optional rotation.
- Visual placement, move/swap, resize, independent auto/manual text scaling, per-card colors and opacity, 16 outlines, 33 palettes, 39 static backgrounds and 28 frames. Optional small frame animations and custom local backgrounds.
- Clock 12/24 hour, date, optional weekday, weather condition/temperature/wind, individual header styling.
- CPU/GPU loads, available temperatures, power, clocks, RAM/free/usage, configured RAM data rate (SMBIOS MT/s), storage, battery and network. Missing fields are not fabricated; combined cards hide unavailable readings.
- CPU source switch: existing CPU-time/LHM clock, or Windows PDH CPU time and estimated frequency. The latter is not guaranteed to match Task Manager exactly because samples and versions differ. GPU stays NVML; hardware temperatures and power remain sensor-derived.
- RGB565 region updates, no continuous full-screen redraw. Automatic port detection is restricted to the supported USB VID/PID. Corrected shutdown/suspend commands and system-tray recovery; shutdown and tray have been physically tested through reboot on the owner's system.

## Quick start

1. Download the Windows x64 release ZIP, extract into a permanent directory; run START.cmd.
2. Use preview first. Close the previous monitor app before enabling USB. Only one writer may own the LCD.
3. Pick supported COM/AUTO and enable USB output. The original app's settings and startup are separate.
4. LibreHardwareMonitor CPU temperature/power/clock requires the bundled read-only bridge, .NET 10 Runtime and elevated user rights; NVIDIA GPU via NVML. Some sensors such as CPU fan RPM may be unavailable, depending on board/driver. NVML target RPM is not a measured tachometer.
5. For optional logon startup: run the included SWITCH-AUTOSTART.ps1 from an elevated PowerShell with -ConfirmSwitch after placing the application permanently and stopping any old writer. RESTORE-ORIGINAL.ps1 disables this Rust startup task; it does not uninstall anything. No BIOS changes, fan control, or drivers installed.

Weather from [Open-Meteo](https://open-meteo.com/) (CC BY 4.0); configurable city. No game telemetry.

## Build and verification

Windows x64, Rust MSVC toolchain: cargo build --release --locked; cargo test --release --locked. The sensor bridge is C# targeting .NET 10: dotnet build sensor-bridge/SensorBridge.csproj -c Release; package its output alongside the Rust executable and documented upstream runtime dependencies (provided in the portable distribution). The executable can run without the optional bridge when sensors are not needed.

63 tests passed, including native Windows PDH sampling, sensor source selection, visual layout and update regions; GUI and real 480 × 320 display tests passed. Screenshots labelled as simulated represent demo data.

## License and credits

GPL-3.0-only. See LICENSE, THIRD_PARTY_NOTICES.md and licenses/ for dependency licenses and corresponding upstream source references. Original Moniknator Python project authored by ProstoDaniil; no borrowed anime/game art is included. LibreHardwareMonitor 0.9.6 and its dependents retain their respective licenses. See the [original project](https://github.com/ProstoDaniil/moniknator).

## 2.0.2 — coordinated sensors and typography

Use the physical USB LCD application alone or together with [Virtual Moniknator 1.3.5](https://github.com/ProstoDaniil/virtual-moniknator-rust). Both applications may use the same official LHM sensor bridge; an exclusive Windows mutex prevents simultaneous low-level polling. Virtual also supports autonomous sensing with explicit same-user elevation when the physical app is closed. When the physical app starts, the standalone provider yields and the physical app resumes ownership. Only fresh local CPU readings are exchanged, never URLs, personal identifiers or remote telemetry.

The Screen tab offers six existing Windows font families: Segoe UI, Tahoma, Arial, Verdana, Consolas and Georgia. Auto, Normal and Bold weights; independent title/primary/details scale (50–180%) and additional weekday/city/condition/wind scale (60–160%) with measured fitting. Individual card and header scaling remains available. Card and header outlines preserve safe text margins. Fonts are selected from Windows, not redistributed.

![Typography selector, simulated dashboard](docs/typography-fonts.png)

![Local sensor sharing controls, simulated dashboard](docs/shared-sensors-control.png)

Read [Usage EN](USAGE.md) and [Инструкция RU](USAGE.ru.md) for standalone/coordinated use and limitations.
## 2.0.4 — GPU dashboard dedicated VRAM

The default full GPU dashboard now shows load, temperature, power and dedicated GPU memory used/total (GiB) in four large cells. GPU clock remains a smaller optional secondary value when room permits. Dedicated VRAM is obtained directly from the NVIDIA NVML sensor; if unavailable or invalid, its cell shows N/A rather than system RAM. Explicitly customized primary fields remain unchanged. No changes to USB transport, sensor-provider coordination or saved configuration.

![GPU dashboard preview](docs/gpu-vram-2.0.4.png)

## 2.0.3 - individual widget typography

In Pages & Widgets, click the Aa badge directly on any widget. Choose a font family and weight independently of other cards, adjust its main/detail/title scales, or reset to inherited global text styling. Click the clock/date/weather header itself, then its Aa control to choose a distinct font and role sizes. Existing layouts retain their global style until you change an individual card. Measured fitting and independent LCD regions remain intact.

![Individual card typography (demo data)](docs/card-typography.png)

![Font selection for one card (demo data)](docs/card-font-menu.png)