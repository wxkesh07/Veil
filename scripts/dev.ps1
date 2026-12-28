$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$env:RUSTC = rustup which rustc
$env:PATH = "$(Split-Path $env:RUSTC);$env:PATH"
rustup run stable cargo run --locked -p veil-cli -- @args
exit $LASTEXITCODE
