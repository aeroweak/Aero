<h1 align="center">AERO</h1>

<p align="center">
  <b>Windows x64 Compatibility &amp; Performance Runtime</b><br>
  Xbox Series (GDK) titles running natively on Windows from your own copy.<br>
  Built for smoother frametimes, lower RAM usage, and sharper textures at speed.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Windows x64">
  <img src="https://img.shields.io/badge/API-DirectX%2012-107C10?style=for-the-badge" alt="DirectX 12">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=for-the-badge" alt="License: GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#highlights">Highlights</a> ·
  <a href="#whats-new-over-lmb-v091">What's New</a> ·
  <a href="#requirements">Requirements</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#configuration">Configuration</a> ·
  <a href="#building-from-source">Build</a> ·
  <a href="#shoutouts">Shoutouts</a>
</p>

Aero runs Xbox Series (GDK) title code natively on Windows x64 by reimplementing console system services and translating graphics workloads to Direct3D 12. Based on **Larp More Better v0.9.1**, Aero focuses on real-world smoothness: fewer background CPU spikes, no clock-drop stutters on black screens, sharper textures while moving fast, and smarter RAM &amp; DirectStorage handling.

> [!IMPORTANT]
> **No game files, keys, or copyrighted assets are included.** You must supply your own legally owned Xbox Series (GDK) title directory already readable on disk. Aero is not affiliated with or endorsed by any game developer or publisher.

## Highlights

| Focus | What Aero Does |
|---|---|
| **Smoother CPU** | Moves D3D12 background shader threads to idle priority — even without Windows Developer Mode |
| **No Clock Drops** | Keeps GPU clocks awake on black screens between scenes so frames don't stutter when play resumes |
| **Crisper Roads** | Disables aggressive VRAM-pressure texture thinning by default + scales kept-mip cache on 10 GiB+ GPUs |
| **Lower RAM** | One-time startup RAM clean-up + Low-RAM `AdvancedSettings.ini` profile (~0.5–1 GB saved) |
| **Faster Streaming** | RAM-tiered DirectStorage workers (4 → 24) and a 512 MB texture upload queue |
| **Dual Builds** | Portable Fat-LTO `x86-64-v3` runtime + dedicated AMD Zen 5 (`larp_runtime_znver5.dll`) build |

## What's New Over LMB v0.9.1

### Performance &amp; Stutter Reduction
- **Idle-priority D3D12 background shader threads (`bgidle.rs`, from Darner):** Automatically sets D3D12 runtime background compile threads to `THREAD_PRIORITY_IDLE` across timed passes up to 10 minutes — reducing CPU spikes even without Windows Developer Mode.
- **GPU stays awake on black screens (`cardawake.rs`, from Tequila v0.7.1):** Runs light timed compute work on a dedicated `larp-card-awake` queue between scenes (up to 60 s) so your card doesn't downclock and stutter when gameplay resumes.
- **RAM-tiered DirectStorage workers (adapted from Darner):** Replaces the fixed 4/6 worker cap with automatic scaling based on installed system RAM:
  - `≤16 GB` → **4 workers**
  - `≤24 GB` → **6 workers**
  - `≤32 GB` → **12 workers**
  - `≤64 GB` → **16 workers**
  - `>64 GB` → **24 workers**
- **One-time startup RAM clean-up (`ramoptimize.rs`):** Trims other user-accessible background processes' working sets once at launch so Windows hands that memory to the game (the game process itself is never touched).
- **Faster pipeline compilation defaults:** Ships with `LARP_PIPELINE_WORKERS=high`, `LARP_PIPELINE_IN_PLAY_BOOST=1`, and `LARP_KEEP_DRAWN_PIPELINES=1`.

### Graphics, Textures &amp; Memory
- **No more blurry roads at speed (`cardmem.rs`, adapted from Darner):** `LARP_VRAM_PRESSURE` is now **OFF by default** so VRAM-pressure thinning won't downgrade road textures while driving fast.
- **Dynamic VRAM texture policy (`texture_policy.rs`, from Tequila v0.7.2):** Scales the kept-mip cache dynamically on GPUs with a 10 GiB+ VRAM budget (`LARP_TEXTURE_POLICY=vram`).
- **Higher texture upload queue:** `LARP_TEX_UPLOAD_BOUND_MB=512` by default for sharper streaming.
- **Low-RAM `AdvancedSettings.ini` profile:** Uses `LARP_PREWARM_TIER=essential`, `LARP_KEEP_LASTING_PIPELINES=0`, `LARP_SHED_DXIL=1`, and `MIMALLOC_PURGE_DELAY=10` to release shader bytecode and return freed memory to Windows faster.
- **World density controls:** Adjust `LARP_LOD_SCALE_DEFAULT`, `LARP_CROWD_DENSITY`, and `LARP_TRAFFIC_DENSITY` directly in `AdvancedSettings.ini`.
- **Upscaling &amp; Frame Generation ready:** Ships with **AMD FSR**, **NVIDIA Streamline / DLSS**, and **Intel XeSS** libraries under `bin/` (`bin/fsr/`, `bin/streamline/`, `bin/xess/`).

### Launcher &amp; UI
- Refreshed **Aero** branding, custom launcher icon, and updated theme/backdrop styling.

## Requirements

- **Windows 10 or 11 (64-bit)** and an **NTFS** drive.
- Your own legally owned Xbox Series (GDK) title files, unpacked on disk.
- **DirectX 12 GPU** (8 GB+ VRAM recommended) and **16 GB+ RAM** (keep the Windows page file enabled on an SSD).

## Quick Start

1. Download and extract the latest **Aero** release zip to a new folder on an NTFS drive.
2. Launch **`larp-launcher.exe`** (Native Setup opens automatically if game files aren't configured yet).
3. Click **Choose Source Folder** and select your own legally owned title directory.
4. Confirm the install folder and free space, then click **Prepare to Play**.
5. Press **Play** — settings unlock once setup finishes.

## Configuration

Every Aero tweak can be adjusted in `AdvancedSettings.ini` or via environment variables:

| Variable | Default | Description |
|---|---|---|
| `LARP_D3D_BG_IDLE` | `1` | Idle priority for D3D12 background shader threads (`0` to disable) |
| `LARP_CARD_AWAKE` | `1` | Keep GPU clocks awake on black screens (`0` to disable) |
| `LARP_RAM_OPTIMIZE_AT_START` | `1` | One-time startup RAM clean-up (`0` to disable) |
| `LARP_TEXTURE_POLICY` | `vram` | Dynamic kept-mip cache scaling on 10 GiB+ GPUs (`off` for legacy cap) |
| `LARP_VRAM_PRESSURE` | `0` | VRAM-pressure texture thinning (`1` to enable) |
| `LARP_TEX_UPLOAD_BOUND_MB` | `512` | Queued texture upload limit in MB (`64..1024`) |
| `LARP_PREWARM_TIER` | `essential` | Shader prewarm tier before gameplay |
| `LARP_PIPELINE_WORKERS` | `high` | Pipeline compile workers (`low`, `medium`, `high`, `max`, or `1..32`) |
| `LARP_PIPELINE_IN_PLAY_BOOST` | `1` | Boost pipeline worker priority during gameplay |
| `LARP_KEEP_DRAWN_PIPELINES` | `1` | Keep drawn pipelines in RAM for faster reuse |
| `LARP_KEEP_LASTING_PIPELINES` | `0` | Keep blocking pipelines in RAM |
| `LARP_SHED_DXIL` | `1` | Release shader bytecode from RAM after compile |
| `MIMALLOC_PURGE_DELAY` | `10` | Faster return of freed memory to Windows (ms) |

## Building from Source

Requires Windows 10/11 x64, Rust (`1.98.1`, pinned in `rust-toolchain.toml`), Visual Studio 2022 C++ Build Tools, and the Windows SDK.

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
