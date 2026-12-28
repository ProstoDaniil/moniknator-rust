# Usage: physical Moniknator and Virtual Moniknator

## Physical only
Extract the Windows x64 release into a permanent folder. Run START.cmd. Use Preview first, select the supported COM/AUTO, then enable USB. Close the older monitor application; never connect two writers to one LCD.
For optional hardware CPU temperature, power, actual clock or fan RPM, install Microsoft's .NET 10 Runtime x64 (if not already available) and enable LibreHardwareMonitor sensors in Connection. Run the application as administrator or use the included optional highest-privilege Scheduled Task. Unavailable sensors remain absent; no fan control.

## Virtual only
Download [Virtual Moniknator 1.3.5](https://github.com/ProstoDaniil/virtual-moniknator-rust/releases/tag/v1.3.5). It is an independent desktop widget with no COM/USB access. Its basic native Windows/NVML sensors do not require elevation. For additional hardware CPU sensors, explicitly enable its hardware provider button and confirm the normal Windows UAC prompt using the **same account**. The official .NET 10 Runtime x64 is needed. Stop its provider via the widget setting or exit Virtual. If a physical monitor application is active, Virtual follows its available shared readings instead; upgrade older physical versions before enabling autonomous sensing.

## Both together (recommended)
Use physical 2.0.2 and Virtual 1.3.5 or later compatible versions. Keep physical LHM enabled and **Share CPU sensors locally with Virtual** enabled in Connection. No second hardware bridge is necessary. A named Windows mutex guards low-level access. If standalone Virtual was started first, it yields when the physical app starts. Physical retries and publishes fresh CPU values after takeover. The shared per-user file is bounded, never remote, with schema, UTC timestamp and optional CPU temperature/power/RPM/actual MHz. More than five seconds old means unavailable. Turning off sharing prevents the physical owner from exporting those values. CPU fan RPM may be unavailable on some boards.

Monitor UI, layout and background settings are independent. Screen fonts are licensed operating-system fonts, not bundled. Native Windows frequency estimates can differ from LHM hardware clock; temperatures and power come from real LHM fields only. No driver installation, BIOS changes or game data is configured by the apps.

[Physical release](https://github.com/ProstoDaniil/moniknator-rust/releases/tag/v2.0.2) · [Virtual release](https://github.com/ProstoDaniil/virtual-moniknator-rust/releases/tag/v1.3.5) · [Microsoft .NET Runtime](https://dotnet.microsoft.com/download/dotnet/10.0)
