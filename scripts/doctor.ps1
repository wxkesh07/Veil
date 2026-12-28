$ErrorActionPreference = 'Stop'
$required = @('git','rustup','node','pnpm')
foreach ($tool in $required) {
    if (-not (Get-Command $tool -ErrorAction SilentlyContinue)) { throw "Missing $tool" }
    Write-Host "Found $tool"
}
rustup run stable rustc -vV
if ($LASTEXITCODE -ne 0) { throw 'Rust stable unavailable' }
rustup component list --installed
node --version
pnpm --version
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
if (-not (Test-Path $vswhere)) { throw 'Missing Visual Studio Build Tools installer' }
$msvc = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
if (-not $msvc) { throw 'Missing MSVC x64 C++ Build Tools' }
Write-Host "Found MSVC at $msvc"
$webview = Join-Path ${env:ProgramFiles(x86)} 'Microsoft\EdgeWebView\Application'
if (-not (Test-Path $webview)) { throw 'Missing Microsoft Edge WebView2 runtime' }
Get-ChildItem $webview -Directory | Select-Object Name
foreach ($tool in @('cargo-audit','cargo-deny','cargo-fuzz')) { if (Get-Command $tool -ErrorAction SilentlyContinue) { Write-Host "Found $tool" } else { Write-Warning "Missing optional $tool" } }
