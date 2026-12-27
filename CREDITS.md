# Credits

## Upstream foundation

This project is a fork of Larp More Better, by way of [larp-frontier]() by CuddlyBlanket (Forgejo), licensed under GPL-3.0-or-later. It includes the Xbox Series GDK loader, some host modules, a d3d12 translation layer and a shader compiler.

## Reproducing a release from source

Building from source is possible but it does require some specific things:
windows 10 or 11 64 bit
Visual studio 2022 build tools with c++ support
The windows sdk
rust 1.98.1. You can pin this version in rust-toolchain.toml file.

It seems that the bin/larp.exe binary is built for x86-64-v3 with the dist Cargo profile and the bin/larp-znver5.exe is built with znver5 and the release-znver5 profile.

This file is used to ensure parity between launcher/compat/v0.6/ and Desktop Launcher settings as well as pinning engine shas.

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

## Third-party notices

See [`LICENSE`](LICENSE) for the `GPL-3.0-or-later` license text and [`packaging/frontier-launcher/THIRD-PARTY.txt`](packaging/frontier-launcher/THIRD-PARTY.txt) for unmodified redistributable runtime libraries, statically linked open-source libraries (`libdeflate` 1.27 under `MIT`, `libopus` 1.5.2 under `BSD-3-Clause`) and `RenoDX` (`MIT`, Carlos Lopez / `clshortfuse` and contributors).
