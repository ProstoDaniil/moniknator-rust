# QA Moniknator Rust 2.0.4 / Windows x64

Base: public tag v2.0.3 (GitHub verified), local version 2.0.3. Physical product only: ProstoDaniil/moniknator-rust. Source based on published tracked files, not private/local user settings.

## Scope
Default GPU large segments [load, temp, power, VRAM]. Clock optional secondary, existing user-customized primary fields retained. Dedicated VRAM: native NVIDIA NVML nvmlDeviceGetMemoryInfo, bytes / 2^30, no RAM fallback. Invalid/missing values preserve N/A in selected VRAM cell. No dependency or sensor bridge changes. The GDI blit safe calling contract was clarified after Clippy identified existing raw HDC warnings (same Win32 calls); app title uses Cargo version.

## Results
- Real 480×320 preview rendering with executable and Windows GDI: full, wide, grid. Verified both real NVML and demo/missing sensor visuals. Native on RTX 5060 Ti yielded 5.340/15.929 GiB at one read; full preset showed 5.3/15.9, narrow GPU card retained same values; synthetic missing sensor showed N/A.
- Public screenshots in docs use labelled simulation, not private live system statistics. The native screenshots remain local and are not necessary for publication.
- Cargo fmt check PASS, Cargo clippy PASS (existing lint warnings, no errors), 65/65 tests PASS on candidate; final Windows x64 Release build PASS. No dependency version changes besides own patch version.
- SensorBridge DLL preserved byte-for-byte; no LHM provider changes. Serial protocol, configuration schema, startup settings and existing user processes unchanged.
- Physical USB LCD not connected/opened or written during this candidate test. No second USB writer or change of startup task; visual QA is the same renderer but not a physical LCD photograph.
- Local candidate only; original installed and 2.0.3 archive remain unchanged.