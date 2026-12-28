<h1 align="center">AERO</h1>

<p align="center"><b>Windows x64 Compatibility & Performance Runtime</b><br>
An Xbox Series (GDK) title running natively on Windows, from your own copy. Tuned for smoother frametimes, lower RAM usage, and sharper textures.</p>

<p align="center">
  <a href="#what-aero-adds">What Aero adds</a> ·
  <a href="#requirements">Requirements</a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#environment-toggles">Toggles</a> ·
  <a href="#building-from-source">Build</a> ·
  <a href="#license">License</a> ·
  <a href="#shoutouts">Shoutouts</a>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg" alt="License: GPL-3.0-or-later"></a>
</p>

Aero runs Xbox Series (GDK) title code natively on Windows x64 by reimplementing console system services and translating graphics workloads to Direct3D 12. It is based on **Larp More Better v0.9.1** and focuses on practical runtime optimizations: fewer CPU spikes, no clock-drop stutters on black screens, sharper textures at speed, and smarter RAM/DirectStorage usage.

> [!IMPORTANT]
> This repository **does not contain any game files, keys, or copyrighted assets**. You must supply your own legally owned Xbox Series (GDK) title directory already readable on disk. Aero is not affiliated with or endorsed by any game developer or publisher.

## What Aero adds

Built on top of **Larp More Better v0.9.1**, Aero introduces:

### Performance & Stutter Reduction
- **Idle-priority D3D12 background shader threads (`bgidle.rs`, from Darner):** Lowers D3D12 runtime background compile threads to `THREAD_PRIORITY_IDLE` across timed passes up to 10 minutes—reducing CPU spikes even **without Windows Developer Mode**.
- **GPU stays awake on black screens (`cardawake.rs`, from Tequila v0.7.1):** Runs light timed compute work on a dedicated `larp-card-awake` queue between scenes (up to 60 s) to stop the GPU from downclocking and stuttering when gameplay resumes.
- **RAM-tiered DirectStorage workers (adapted from Darner):** Replaces the fixed 4/6 worker cap with automatic scaling based on installed RAM:
  - `≤16 GB` → 4 workers
  - `≤24 GB` → 6 workers
  - `≤32 GB` → 12 workers
  - `≤64 GB` → 16 workers
  - `>64 GB` → 24 workers
- **One-time startup RAM clean-up (`ramoptimize.rs`):** Trims other user-accessible background processes' working sets once at launch so Windows can give that memory to the game (the game process itself is never touched).
- **Faster pipeline compilation defaults:** Ships with `LARP_PIPELINE_WORKERS=high`, `LARP_PIPELINE_IN_PLAY_BOOST=1`, and `LARP_KEEP_DRAWN_PIPELINES=1` in `AdvancedSettings.ini`.
- **Dual Fat-LTO builds:** Portable `x86-64-v3` runtime plus a dedicated AMD Zen 5 (`larp_runtime_znver5.dll`) build.

### Graphics, Textures & Memory
- **Sharper roads at high speed (`cardmem.rs`, adapted from Darner):** `LARP_VRAM_PRESSURE` is now **OFF by default** so VRAM-pressure thinning does not blur textures while driving fast (`LARP_VRAM_PRESSURE=1` re-enables it).
- **Dynamic VRAM texture policy (`texture_policy.rs`, from Tequila v0.7.2):** Adds `LARP_TEXTURE_POLICY=vram` so GPUs with a 10 GiB+ VRAM budget scale the kept-mip cache dynamically instead of hitting the legacy fixed cap.
- **Higher texture upload queue:** `LARP_TEX_UPLOAD_BOUND_MB=512` by default for crisper streaming.
- **Low-RAM `AdvancedSettings.ini` profile (~0.5–1 GB saved):** Uses `LARP_PREWARM_TIER=essential`, `LARP_KEEP_LASTING_PIPELINES=0`, `LARP_SHED_DXIL=1`, and `MIMALLOC_PURGE_DELAY=10` to release unused shader bytecode and return memory to Windows faster.
- **World density controls:** Tune `LARP_LOD_SCALE_DEFAULT`, `LARP_CROWD_DENSITY`, and `LARP_TRAFFIC_DENSITY` directly in `AdvancedSettings.ini`.
- **Upscaling & Frame Generation ready:** Packages **AMD FSR**, **NVIDIA Streamline / DLSS**, and **Intel XeSS** libraries under `bin/` (`bin/fsr/`, `bin/streamline/`, `bin/xess/`).

### Launcher & UI
- Refreshed **Aero** branding, custom launcher icon, and updated UI theme/backdrop styling.

## Requirements

- **Windows 10 or 11 (64-bit)** and an NTFS drive.
- Your own legally owned Xbox Series (GDK) title files, unpacked on disk.
- A DirectX 12 GPU (8 GB+ VRAM recommended) and 16 GB+ system RAM (on 16 GB, keep the Windows page file enabled on an SSD).

## Quick start

1. Download and extract the Aero release zip to a new folder on an NTFS drive.
2. Open **`larp-launcher.exe`** (Native Setup launches automatically if game files aren't configured yet).
3. Click **Choose Source Folder** and select your own legally owned title files.
4. Check the install folder and free space, then click **Prepare to Play** to set up `larp.exe` and texture packs.
5. Press **Play**. Settings unlock once the game files are ready.

## Environment toggles

All Aero features can be tuned in `AdvancedSettings.ini` or via environment variables:

| Variable | Default | Effect |
|---|---|---|
| `LARP_D3D_BG_IDLE` | `1` | Set D3D12 background shader threads to idle priority (`0` to disable) |
| `LARP_CARD_AWAKE` | `1` | Keep GPU clocks awake during black screens (`0` to disable) |
| `LARP_RAM_OPTIMIZE_AT_START` | `1` | One-time startup RAM clean-up (`0` to disable) |
| `LARP_TEXTURE_POLICY` | `vram` | Dynamic kept-mip cache scaling on 10 GiB+ GPUs (`off` for legacy cap) |
| `LARP_VRAM_PRESSURE` | `0` | VRAM-pressure texture thinning (`1` to enable) |
| `LARP_TEX_UPLOAD_BOUND_MB` | `512` | Queued texture upload limit in MB (`64..1024`) |
| `LARP_PREWARM_TIER` | `essential` | Shader prewarm tier before gameplay |
| `LARP_PIPELINE_WORKERS` | `high` | Pipeline compile worker count (`low`, `medium`, `high`, `max`, or `1..32`) |
| `LARP_PIPELINE_IN_PLAY_BOOST` | `1` | Boost pipeline worker priority during gameplay |
| `LARP_KEEP_DRAWN_PIPELINES` | `1` | Keep drawn pipelines in RAM for faster reuse |
| `LARP_KEEP_LASTING_PIPELINES` | `0` | Keep blocking pipelines in RAM |
| `LARP_SHED_DXIL` | `1` | Release shader bytecode from RAM after compilation |
| `MIMALLOC_PURGE_DELAY` | `10` | Faster return of freed memory to Windows (ms) |

## Building from source

Requirements: Windows 10/11 x64, Rust (`1.98.1` pinned in `rust-toolchain.toml`), Visual Studio 2022 C++ Build Tools, and the Windows SDK.

```powershell
# 1. Runtime (x86-64-v3, Fat-LTO)
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --profile dist --locked --target x86_64-pc-windows-msvc -p larp

# 2. Runtime (AMD Zen 5, Fat-LTO)
$env:RUSTFLAGS = "-C target-cpu=znver5"
cargo build --profile release-znver5 --locked --target x86_64-pc-windows-msvc -p larp

# 3. Shader baker
cargo build --release --locked --target x86_64-pc-windows-msvc -p larp-shader-baker

# 4. Desktop launcher
Set-Location launcher
Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
cargo build --release --locked --target x86_64-pc-windows-msvc -p larp-launcher
