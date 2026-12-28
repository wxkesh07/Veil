$ErrorActionPreference = 'Stop'
& "$PSScriptRoot/doctor.ps1"
Write-Host 'Install any prerequisites reported missing using their official installers. No system settings are modified by this script.'
