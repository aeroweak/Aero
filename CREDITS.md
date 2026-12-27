# Credits and Build Lineage

## Upstream foundation

Aero is based on and a fork of **Larp More Better**, distributed under the `GPL-3.0-or-later` license. It includes the Xbox Series GDK loader, host modules, a Direct3D 12 translation layer, a shader compiler, and the desktop launcher (`launcher/`).

## Reproducing a release from source

Building from source requires:
- Windows 10 or 11 (64-bit)
- Visual Studio 2022 Build Tools with C++ support
- The Windows SDK
- Rust toolchain pinned in `rust-toolchain.toml`

```powershell
# 1. Verify workspace tests
cargo test --workspace --locked

# 2. Build bin\larp.exe (x86-64-v3 Fat-LTO profile)
$env:RUSTFLAGS = "-C target-cpu=x86-64-v3"
cargo build --profile dist --locked --target x86_64-pc-windows-msvc -p larp

# 3. Build bin\larp-znver5.exe (AMD Zen 5 Fat-LTO profile)
$env:RUSTFLAGS = "-C target-cpu=znver5"
cargo build --profile release-znver5 --locked --target x86_64-pc-windows-msvc -p larp

# 4. Test and build larp-launcher.exe
Set-Location launcher
Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue
cargo test --locked --release
cargo build --locked --release --target x86_64-pc-windows-msvc -p larp-launcher
```

## Ported code

`crates/larp-gpu/src/bgidle.rs` is from **Darner** (`GPL-3.0-or-later`).

`crates/larp-gpu/src/cardawake.rs` is from **Tequila** v0.7.1 (`GPL-3.0-or-later`).

## Third-party notices

See [`LICENSE`](LICENSE) for the `GPL-3.0-or-later` license text and [`packaging/frontier-launcher/THIRD-PARTY.txt`](packaging/frontier-launcher/THIRD-PARTY.txt) for unmodified redistributable runtime libraries and statically linked open-source libraries (`libdeflate` 1.27 under `MIT`, `libopus` 1.5.2 under `BSD-3-Clause`).
