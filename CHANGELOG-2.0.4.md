# Moniknator Rust 2.0.4

## RU
- В стандартном полном пресете GPU четвёртая крупная ячейка показывает занято/всего VRAM (GiB), используя фактический датчик NVIDIA NVML.
- Частота GPU остаётся небольшой дополнительной строкой, если хватает места.
- N/A при недоступном или некорректном датчике, без подстановки системной RAM.
- Вручную выбранные крупные поля, параметры шрифта, остальные пресеты и USB/LHM не изменены.

## EN
- The default full GPU preset's fourth large cell shows dedicated VRAM used/total (GiB) from the actual NVIDIA NVML sensor.
- GPU clock remains a smaller secondary field when space permits.
- N/A for a missing or invalid sensor, never substituting system RAM.
- User-selected large fields, typography, other presets, USB and LHM behavior remain unchanged.