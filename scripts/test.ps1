$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
$env:RUSTC = rustup which rustc
$env:RUSTDOC = rustup which rustdoc
$env:PATH = "$(Split-Path $env:RUSTC);$env:PATH"
rustup run stable cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
rustup run stable cargo test --locked --workspace
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
rustup run stable cargo clippy --locked --workspace --all-targets -- -D warnings
exit $LASTEXITCODE
