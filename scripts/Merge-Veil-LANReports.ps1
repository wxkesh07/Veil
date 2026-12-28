[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$ReportA,
    [Parameter(Mandatory)][string]$ReportB,
    [string]$Output = (Join-Path (Get-Location) 'Veil-LAN-Combined.json')
)
$ErrorActionPreference = 'Stop'
$a = Get-Content -LiteralPath $ReportA -Raw | ConvertFrom-Json
$b = Get-Content -LiteralPath $ReportB -Raw | ConvertFrom-Json
$checks = [Collections.Generic.List[object]]::new()
function Check([string]$Name,[bool]$Passed,[string]$Detail='') {
    $checks.Add([pscustomobject]@{name=$Name;passed=$Passed;detail=$Detail})
}
function PublicPin($Pin) { return $Pin -match '^[a-f0-9]{64}$' }
function IsLanAddress($Address) {
    $ip = $null
    return [Net.IPAddress]::TryParse($Address,[ref]$ip) -and
        $ip.AddressFamily -eq [Net.Sockets.AddressFamily]::InterNetwork -and
        -not [Net.IPAddress]::IsLoopback($ip) -and $Address -ne '0.0.0.0'
}
Check 'Role and session match' ($a.role -eq 'A' -and $b.role -eq 'B' -and $a.sessionId -eq $b.sessionId -and $a.port -eq $b.port)
Check 'Distinct computers and reciprocal non-loopback addresses' ($a.computerName -ne $b.computerName -and
    (IsLanAddress $a.localAddress) -and (IsLanAddress $b.localAddress) -and
    $a.localAddress -ne $b.localAddress -and $a.localAddress -eq $b.peerAddress -and $b.localAddress -eq $a.peerAddress)
Check 'Peer fingerprints independently confirmed and reciprocal' ($a.peerFingerprintConfirmed -eq $true -and
    $b.peerFingerprintConfirmed -eq $true -and (PublicPin $a.localFingerprint) -and (PublicPin $b.localFingerprint) -and
    $a.localFingerprint -ne $b.localFingerprint -and $a.localFingerprint -eq $b.peerFingerprint -and $b.localFingerprint -eq $a.peerFingerprint)
# Use the SHA-256 of the exact v0.1.0 release CLI.
$expectedCli = '607170b1db97bfa183ebd756a65edf2c6a9a87431f1e3882c80c7dd240fc0111'
Check 'Exact v0.1.0 CLI executable on both computers' ($a.cliSha256 -eq $expectedCli -and $b.cliSha256 -eq $expectedCli)
Check 'Both report completion' ($a.status -eq 'PASS_PENDING_PEER_REPORT' -and $b.status -eq 'PASS_PENDING_PEER_REPORT')
$ids = @('01-message-A','02-message-B','03-empty-A','04-small-B','05-large-A','06-large-B','07-wrong-pin-A','08-wrong-pin-B','09-interrupt-A','10-cancel-local')
Check 'Exactly ten tests per report' (@($a.tests).Count -eq 10 -and @($b.tests).Count -eq 10)
foreach ($id in $ids) {
    $left = @($a.tests | Where-Object {$_.id -eq $id})
    $right = @($b.tests | Where-Object {$_.id -eq $id})
    if ($left.Count -ne 1 -or $right.Count -ne 1) {
        Check "$id paired evidence" $false 'Missing or duplicate phase.'
        continue
    }
    $one = $left[0]; $two = $right[0]
    $pass = $one.status -eq 'PASS' -and $two.status -eq 'PASS'
    if ($id -eq '10-cancel-local') {
        Check "$id paired evidence" $pass
        continue
    }
    $sender = if ($id.EndsWith('-A')) {$one} else {$two}
    $receiver = if ($id.EndsWith('-A')) {$two} else {$one}
    $pass = $pass -and $sender.action -eq 'send' -and $receiver.action -eq 'receive'
    if ($id -match '^(03|04|05|06)-') {
        $pass = $pass -and (PublicPin $sender.sourceSha256) -and
            $sender.sourceSha256 -eq $receiver.receivedSha256 -and
            $sender.sourceSha256 -eq $receiver.expectedSha256 -and
            $sender.expectedBytes -eq $receiver.receivedBytes
        Check "$id paired file integrity" $pass "$($receiver.receivedBytes) bytes; SHA-256 $($receiver.receivedSha256)"
    } elseif ($id -eq '09-interrupt-A') {
        $pass = $pass -and $receiver.partialFileObserved -eq $true -and $receiver.finalFileExists -eq $false
        Check "$id interrupted transfer cleanup" $pass
    } else {
        Check "$id paired evidence" $pass
    }
}
$passed = @($checks | Where-Object {-not $_.passed}).Count -eq 0
$combined=[ordered]@{
    schemaVersion=1
    generatedUtc=[DateTime]::UtcNow.ToString('o')
    result=$(if($passed){'PASS_PENDING_HUMAN_LAN_REVIEW'}else{'REVIEW_REQUIRED'})
    checks=$checks.ToArray()
    deviceA=$a
    deviceB=$b
}
$combined | ConvertTo-Json -Depth 15 | Set-Content -LiteralPath $Output -Encoding UTF8
Write-Host "Combined report: $Output"
Write-Host "Result: $($combined.result)"
if (-not $passed) { $checks | Where-Object {-not $_.passed} | Format-Table name,detail -AutoSize; exit 1 }
