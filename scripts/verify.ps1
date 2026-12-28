$ErrorActionPreference = 'Stop'
& "$PSScriptRoot/doctor.ps1"
& "$PSScriptRoot/test.ps1"
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
& "$PSScriptRoot/audit.ps1"
exit $LASTEXITCODE
