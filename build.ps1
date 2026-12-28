# Aero: fully optimized build (Fat LTO, x86-64-v3). Same commands as CREDITS.md.
$ErrorActionPreference = 'Stop'
$env:RUSTFLAGS = '-C target-cpu=x86-64-v3'
cargo build --profile dist --locked --target x86_64-pc-windows-msvc -p larp
if ($LASTEXITCODE) { exit $LASTEXITCODE }
Remove-Item Env:RUSTFLAGS
Set-Location launcher
cargo build --locked --release --target x86_64-pc-windows-msvc -p larp-launcher
$code = $LASTEXITCODE
Set-Location ..
exit $code
