$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot/.."
cargo audit
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo deny check
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
cargo audit --file apps/desktop/src-tauri/Cargo.lock
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Set-Location apps/desktop
pnpm audit --prod
exit $LASTEXITCODE
