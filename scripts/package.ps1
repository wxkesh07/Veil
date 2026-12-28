$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/../apps/desktop"
$env:RUSTC = rustup which rustc
$env:RUSTDOC = rustup which rustdoc
$env:PATH = "$(Split-Path $env:RUSTC);$env:PATH"
pnpm install --frozen-lockfile
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
pnpm tauri build --target x86_64-pc-windows-msvc
exit $LASTEXITCODE
