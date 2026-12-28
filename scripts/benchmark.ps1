$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$env:RUSTC = rustup which rustc
$env:RUSTDOC = rustup which rustdoc
$env:PATH = "$(Split-Path $env:RUSTC);$env:PATH"
cargo bench --locked -p veil-crypto --bench algorithms
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo bench --locked -p veil-core --bench network
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
python scripts/export_benchmarks.py
exit $LASTEXITCODE
