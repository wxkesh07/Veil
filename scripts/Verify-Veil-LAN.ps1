[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidateSet('A','B')][string]$Role,
    [Parameter(Mandatory)][string]$LocalAddress,
    [Parameter(Mandatory)][string]$PeerAddress,
    [Parameter(Mandatory)][ValidatePattern('^[A-Za-z0-9_-]{3,32}$')][string]$SessionId,
    [ValidateRange(1024,65535)][int]$Port = 9100,
    [ValidateRange(30,900)][int]$TimeoutSeconds = 180,
    [ValidateRange(64,512)][int]$InterruptMiB = 256,
    [ValidateRange(500,30000)][int]$InterruptAfterMilliseconds = 3000,
    [string]$CliPath = (Join-Path $PSScriptRoot 'veil-cli.exe'),
    [string]$ReportRoot = (Join-Path $PSScriptRoot 'LAN-Reports')
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2
function Assert-IPv4([string]$Address) {
    $value = $null
    if (-not [Net.IPAddress]::TryParse($Address,[ref]$value) -or
        $value.AddressFamily -ne [Net.Sockets.AddressFamily]::InterNetwork -or
        $value.ToString() -ne $Address -or $Address -eq '0.0.0.0' -or
        [Net.IPAddress]::IsLoopback($value)) {
        throw "Specify an actual non-loopback IPv4 address: $Address"
    }
}
Assert-IPv4 $LocalAddress
Assert-IPv4 $PeerAddress
if ($LocalAddress -eq $PeerAddress) { throw 'Use two devices with distinct IPv4 addresses.' }
$interface = Get-NetIPAddress -AddressFamily IPv4 -IPAddress $LocalAddress -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $interface) { throw "$LocalAddress is not assigned to this device. Run ipconfig." }
$CliPath = (Resolve-Path -LiteralPath $CliPath).Path
$peerRole = if ($Role -eq 'A') {'B'} else {'A'}
$profile = "lan-$SessionId-$Role"
$localEndpoint = "$($LocalAddress):$Port"
$peerEndpoint = "$($PeerAddress):$Port"
$dir = Join-Path $ReportRoot "$SessionId-$Role-$([Guid]::NewGuid().ToString('N').Substring(0,8))"
New-Item -ItemType Directory -Path $dir -Force | Out-Null
$dir = (Resolve-Path -LiteralPath $dir).Path
$reportPath = Join-Path $dir "Veil-LAN-$SessionId-$Role.json"
$report = [ordered]@{
    schemaVersion=1; sessionId=$SessionId; role=$Role
    computerName=$env:COMPUTERNAME; windowsVersion=[Environment]::OSVersion.VersionString
    interface=$interface.InterfaceAlias; localAddress=$LocalAddress; peerAddress=$PeerAddress
    port=$Port; startedUtc=[DateTime]::UtcNow.ToString('o')
    cliSha256=$null; localFingerprint=$null; peerFingerprint=$null
    peerFingerprintConfirmed=$false; status='IN_PROGRESS'; tests=@()
}
function Save-Report { $report | ConvertTo-Json -Depth 10 | Set-Content -LiteralPath $reportPath -Encoding UTF8 }
function Get-Sha256([string]$Path) {
    $algorithm = [Security.Cryptography.SHA256]::Create()
    $stream = [IO.File]::OpenRead($Path)
    try { return ([BitConverter]::ToString($algorithm.ComputeHash($stream))).Replace('-','').ToLowerInvariant() }
    finally { $stream.Dispose(); $algorithm.Dispose() }
}
function Start-Cli([string[]]$Arguments,[string]$LogName) {
    $line = ($Arguments | ForEach-Object {
        if ($_ -match '["\r\n]') { throw 'Invalid CLI argument.' }
        '"' + ($_ -replace '(\\+)$','$1$1') + '"'
    }) -join ' '
    $outFile = Join-Path $dir "$LogName.stdout.txt"
    $errFile = Join-Path $dir "$LogName.stderr.txt"
    $proc = Start-Process -FilePath $CliPath -ArgumentList $line -PassThru -RedirectStandardOutput $outFile -RedirectStandardError $errFile -WindowStyle Hidden
    $null = $proc.Handle
    return [pscustomobject]@{ Process=$proc; Out=$outFile; Err=$errFile }
}
function Stop-Owned($Job) {
    if ($null -ne $Job -and -not $Job.Process.HasExited) {
        $Job.Process.Kill()
        $Job.Process.WaitForExit()
    }
}
function Read-Log([string]$Path) {
    if (Test-Path -LiteralPath $Path) {
        $content = Get-Content -LiteralPath $Path -Raw -ErrorAction SilentlyContinue
        if ($null -ne $content) { return $content.Trim() }
    }
    return ''
}
function Get-Result($Job,[int]$Seconds) {
    $timedOut = -not $Job.Process.WaitForExit($Seconds * 1000)
    if ($timedOut) { Stop-Owned $Job }
    return [ordered]@{exitCode=$Job.Process.ExitCode; timedOut=$timedOut; stdout=(Read-Log $Job.Out); stderr=(Read-Log $Job.Err)}
}
function Wait-Listener($Job) {
    $deadline = [DateTime]::UtcNow.AddSeconds(10)
    do {
        if ((Read-Log $Job.Out) -match '(?m)^Listening on ') { return $true }
        if ($Job.Process.HasExited) { return $false }
        Start-Sleep -Milliseconds 100
    } while ([DateTime]::UtcNow -lt $deadline)
    return $false
}
function New-Fixture([string]$Path,[long]$Size,[string]$Label) {
    $algorithm = [Security.Cryptography.SHA256]::Create()
    try { $seed = $algorithm.ComputeHash([Text.Encoding]::UTF8.GetBytes("$SessionId/$Label")) }
    finally { $algorithm.Dispose() }
    $buffer = New-Object byte[] 65536
    for ($i=0; $i -lt $buffer.Length; $i += $seed.Length) { [Array]::Copy($seed,0,$buffer,$i,$seed.Length) }
    $file = [IO.File]::Open($Path,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write)
    try {
        $remaining = $Size
        while ($remaining -gt 0) {
            $count = [int][Math]::Min($remaining,$buffer.Length)
            $file.Write($buffer,0,$count)
            $remaining -= $count
        }
    } finally { $file.Dispose() }
}
function Get-PartialState([string]$Directory) {
    $files = @([IO.Directory]::EnumerateFiles($Directory))
    $sum = [long]0
    foreach ($path in $files) {
        try { $sum += ([IO.FileInfo]::new($path)).Length } catch { }
    }
    return [pscustomobject]@{ Count=$files.Count; Bytes=$sum }
}
function Invoke-Phase([string]$Id,[string]$Sender,[string]$Kind,[long]$Size = 0) {
    $sending = $Role -eq $Sender
    $receiver = if ($Sender -eq 'A') {'B'} else {'A'}
    $test = [ordered]@{
        id=$Id; direction="$Sender-to-$receiver"; kind=$Kind
        action=$(if ($sending) {'send'} else {'receive'})
        startedUtc=[DateTime]::UtcNow.ToString('o'); status='INCOMPLETE'
        expectedBytes=$null; expectedSha256=$null; sourceSha256=$null
        receivedSha256=$null; receivedBytes=$null; partialBytesObserved=$null; partialFileObserved=$null
        finalFileExists=$null; process=$null; detail=$null
    }
    $job = $null
    try {
        $isFile = $Kind -in @('file','interrupt')
        $message = "Veil-$SessionId-$Id"
        if ($isFile) {
            $filename = "$SessionId-$Id.bin"
            $fixture = Join-Path $dir $filename
            New-Fixture $fixture $Size $Id
            $test.expectedBytes = $Size
            $test.expectedSha256 = Get-Sha256 $fixture
            if ($sending) { $test.sourceSha256 = $test.expectedSha256 }
            $receiveDir = Join-Path $dir "received-$Id"
            New-Item -ItemType Directory -Path $receiveDir | Out-Null
            $target = Join-Path $receiveDir $filename
        }
        Write-Host ""
        Write-Host "[$Id] $Sender-to-$receiver $Kind" -ForegroundColor Cyan
        if ($sending) {
            Read-Host "Press Enter only when device $peerRole displays READY for $Id" | Out-Null
            $pin = $report.peerFingerprint
            if ($Kind -eq 'wrong-pin') {
                $first = if ($pin[0] -eq '0') {'1'} else {'0'}
                $pin = $first + $pin.Substring(1)
            }
            $command = if ($isFile) {'file'} else {'send'}
            $payload = if ($isFile) {$fixture} else {$message}
            $job = Start-Cli @($command,$profile,$peerEndpoint,$pin,$payload) $Id
            if ($Kind -eq 'interrupt') {
                Start-Sleep -Milliseconds $InterruptAfterMilliseconds
                if ($job.Process.HasExited) {
                    $test.process = Get-Result $job 1
                    $test.detail = 'Sender finished before controlled interruption; receiving report determines whether a partial transfer occurred.'
                } else {
                    Stop-Owned $job
                    $test.process = Get-Result $job 1
                    $test.status = 'PASS'
                    $test.detail = 'Owned sending process stopped; receiving report must confirm partial bytes and cleanup.'
                }
            } else {
                $result = Get-Result $job $TimeoutSeconds
                $test.process = $result
                if ($Kind -eq 'wrong-pin') {
                    if (-not $result.timedOut -and $result.exitCode -ne 0 -and $result.stderr -notmatch 'refused|timed out|unreachable') {
                        $test.status = 'PASS'; $test.detail = 'Connection failed with incorrect pin; receiver must confirm authentication rejection.'
                    } else { $test.status = 'FAIL'; $test.detail = 'Expected authentication failure on a reachable peer.' }
                } else {
                    $ack = if ($isFile) {'file verified'} else {'received'}
                    if (-not $result.timedOut -and $result.exitCode -eq 0 -and $result.stdout -eq $ack) {
                        $test.status = 'PASS'; $test.detail = "Authenticated receipt: $ack"
                    } else { $test.status = 'FAIL'; $test.detail = "Expected authenticated receipt '$ack'." }
                }
            }
        } else {
            $arguments = @('listen',$profile,$localEndpoint,$report.peerFingerprint)
            if ($isFile) { $arguments += $receiveDir }
            $job = Start-Cli $arguments $Id
            if (-not (Wait-Listener $job)) { throw 'Listener did not become ready.' }
            Write-Host "READY $Id on $localEndpoint - tell device $peerRole to press Enter." -ForegroundColor Green
            if ($Kind -eq 'interrupt') {
                $peak = [long]0
                $partialSeen = $false
                $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
                while (-not $job.Process.HasExited -and [DateTime]::UtcNow -lt $deadline) {
                    $sample = Get-PartialState $receiveDir
                    if ($sample.Count -gt 0) { $partialSeen = $true }
                    $peak = [Math]::Max($peak,$sample.Bytes)
                    Start-Sleep -Milliseconds 50
                }
                $test.partialBytesObserved = $peak
                $test.partialFileObserved = $partialSeen
            }
            $result = Get-Result $job $(if ($Kind -eq 'interrupt') {1} else {$TimeoutSeconds})
            $test.process = $result
            if ($Kind -eq 'wrong-pin') {
                if (-not $result.timedOut -and $result.exitCode -ne 0 -and $result.stderr -match 'wrong recipient|untrusted initiator|signature verification') {
                    $test.status = 'PASS'; $test.detail = 'Receiver explicitly rejected the mismatched identity.'
                } else { $test.status = 'FAIL'; $test.detail = 'Expected explicit authentication rejection.' }
            } elseif ($isFile) {
                $test.finalFileExists = Test-Path -LiteralPath $target -PathType Leaf
                if ($test.finalFileExists) {
                    $test.receivedBytes = (Get-Item -LiteralPath $target).Length
                    $test.receivedSha256 = Get-Sha256 $target
                }
                if ($Kind -eq 'interrupt') {
                    $remainingFiles = @(Get-ChildItem -LiteralPath $receiveDir -File -Force).Count
                    if (-not $result.timedOut -and $result.exitCode -ne 0 -and $test.partialFileObserved -and
                        -not $test.finalFileExists -and $remainingFiles -eq 0) {
                        $test.status = 'PASS'; $test.detail = 'Temporary receive file observed; interrupted file rejected and temporary file removed.'
                    } elseif ($test.finalFileExists -or $remainingFiles -gt 0) {
                        $test.status = 'FAIL'; $test.detail = "Interruption did not prevent final/partial file persistence; remaining files: $remainingFiles."
                    } else { $test.detail = 'No confirmed partial data or abnormal disconnect; interruption test inconclusive.' }
                } elseif (-not $result.timedOut -and $result.exitCode -eq 0 -and
                    $test.receivedBytes -eq $Size -and $test.receivedSha256 -eq $test.expectedSha256) {
                    $test.status = 'PASS'; $test.detail = 'Received size and independently generated expected SHA-256 match.'
                } else { $test.status = 'FAIL'; $test.detail = 'File integrity or transfer failed.' }
            } elseif (-not $result.timedOut -and $result.exitCode -eq 0 -and $result.stdout -match "(?m)^$message$") {
                $test.status = 'PASS'; $test.detail = 'Expected session-specific message received.'
            } else { $test.status = 'FAIL'; $test.detail = 'Expected session-specific message not received.' }
        }
    } catch {
        $test.status = 'FAIL'; $test.detail = $_.Exception.Message
        if ($null -ne $job) {
            Stop-Owned $job
            if ($null -eq $test.process) { $test.process = Get-Result $job 1 }
        }
    } finally {
        Stop-Owned $job
        $test.completedUtc = [DateTime]::UtcNow.ToString('o')
        $report.tests += [pscustomobject]$test
        Save-Report
    }
    Write-Host "$Id : $($test.status) - $($test.detail)" -ForegroundColor $(if ($test.status -eq 'PASS') {'Green'} else {'Yellow'})
    if ($test.status -ne 'PASS') { Read-Host 'Coordinate with the other device and press Enter for the next phase' | Out-Null }
}
try {
    $report.cliSha256 = Get-Sha256 $CliPath
    Save-Report
    $identity = Get-Result (Start-Cli @('identity',$profile) 'identity') 30
    $report.identityProcess = $identity
    if ($identity.exitCode -ne 0 -or $identity.stdout -notmatch '^[a-f0-9]{64}$') {
        throw "Could not obtain local identity: $($identity.stderr)"
    }
    $report.localFingerprint = $identity.stdout
    Write-Host "Device $Role fingerprint: $($report.localFingerprint)" -ForegroundColor Cyan
    Write-Host 'Exchange public fingerprints directly with the other device.'
    do { $pin = (Read-Host "Enter device $peerRole fingerprint").Trim().ToLowerInvariant() }
    while ($pin -notmatch '^[a-f0-9]{64}$' -or $pin -eq $report.localFingerprint)
    $report.peerFingerprint = $pin
    if ((Read-Host 'Compare fingerprints independently. Type VERIFIED to confirm') -cne 'VERIFIED') { throw 'Peer fingerprint was not confirmed.' }
    $report.peerFingerprintConfirmed = $true
    Save-Report
    Write-Host "Use matching SessionId=$SessionId and Port=$Port on both devices."
    Invoke-Phase '01-message-A' 'A' 'message'
    Invoke-Phase '02-message-B' 'B' 'message'
    Invoke-Phase '03-empty-A' 'A' 'file' 0
    Invoke-Phase '04-small-B' 'B' 'file' 4096
    Invoke-Phase '05-large-A' 'A' 'file' (64MB)
    Invoke-Phase '06-large-B' 'B' 'file' (64MB)
    Invoke-Phase '07-wrong-pin-A' 'A' 'wrong-pin'
    Invoke-Phase '08-wrong-pin-B' 'B' 'wrong-pin'
    Invoke-Phase '09-interrupt-A' 'A' 'interrupt' ([long]$InterruptMiB * 1MB)
    $job = $null
    $cancel = [ordered]@{id='10-cancel-local';direction='local';kind='cancel';action='listen';status='FAIL';detail=$null}
    try {
        $job = Start-Cli @('listen',$profile,$localEndpoint,$report.peerFingerprint) 'cancel-local'
        if (Wait-Listener $job) {
            Stop-Owned $job
            $cancel.status = 'PASS'
            $cancel.detail = 'Owned idle CLI listener terminated; desktop Cancel button not exercised by this CLI test.'
        } else { $cancel.detail = 'Listener did not become ready.' }
    } catch { $cancel.detail = $_.Exception.Message }
    finally { Stop-Owned $job; $report.tests += [pscustomobject]$cancel; Save-Report }
    $report.status = if (@($report.tests | Where-Object {$_.status -ne 'PASS'}).Count -eq 0) {'PASS_PENDING_PEER_REPORT'} else {'REVIEW_REQUIRED'}
} catch {
    $report.status = 'REVIEW_REQUIRED'
    $report.error = $_.Exception.Message
    $report.errorLocation = $_.ScriptStackTrace
    Write-Warning $_.Exception.Message
} finally {
    $report.completedUtc = [DateTime]::UtcNow.ToString('o')
    Save-Report
    Write-Host "Report: $reportPath" -ForegroundColor Cyan
    Write-Host "Result: $($report.status)"
    Write-Host 'Send both devices JSON reports together. A single-device PASS does not verify the whole LAN test.'
}
