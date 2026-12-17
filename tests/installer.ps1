# Installs, checks and removes VIRO with the NSIS installer, then the MSI.
# It changes the machine it runs on, so it refuses to run outside CI or a VM.
param([switch]$ThisIsADisposableMachine)

$ErrorActionPreference = 'Stop'
if (-not $env:CI -and -not $ThisIsADisposableMachine) {
    throw 'Run this only on a disposable machine, with -ThisIsADisposableMachine.'
}

$bundle = Join-Path $PSScriptRoot '..\target\release\bundle'
$nsis = (Get-ChildItem "$bundle\nsis\*-setup.exe" | Select-Object -First 1).FullName
$msi = (Get-ChildItem "$bundle\msi\*.msi" | Select-Object -First 1).FullName
$program = Join-Path $env:ProgramFiles 'VIRO\viro.exe'

function Invoke-Checked($file, $arguments) {
    $process = Start-Process $file -ArgumentList $arguments -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$file $arguments exited with $($process.ExitCode)" }
}

function Wait-Removed {
    foreach ($attempt in 1..30) {
        if (-not (Test-Path $program)) { return }
        Start-Sleep -Seconds 1
    }
    throw "$program is still present after uninstalling"
}

function Test-Installed {
    if (-not (Test-Path $program)) { throw "$program was not installed" }
    Invoke-Checked $program 'restore --all'
}

Invoke-Checked $nsis '/S'
Test-Installed
Invoke-Checked (Join-Path (Split-Path $program) 'uninstall.exe') '/S'
Wait-Removed
'NSIS installer passed.'

Invoke-Checked 'msiexec.exe' "/i `"$msi`" /qn"
Test-Installed
Invoke-Checked 'msiexec.exe' "/x `"$msi`" /qn"
Wait-Removed
'MSI installer passed.'
