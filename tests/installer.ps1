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
$folder = Split-Path $program
$run = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run'

# By class: VIRO's hidden helper window counts as visible, so .NET's MainWindowHandle could be it.
Add-Type -Namespace Viro -Name User32 -MemberDefinition @'
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern System.IntPtr FindWindow(string className, string title);
[DllImport("user32.dll")]
public static extern bool PostMessage(System.IntPtr window, uint message, System.IntPtr w, System.IntPtr l);
'@

function Invoke-Checked($file, $arguments) {
    $process = Start-Process $file -ArgumentList $arguments -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "$file $arguments exited with $($process.ExitCode)" }
}

function Wait-Until($failure, [scriptblock]$condition) {
    foreach ($attempt in 1..60) {
        if (& $condition) { return }
        Start-Sleep -Milliseconds 500
    }
    throw $failure
}

function Get-Window { [Viro.User32]::FindWindow('Tauri Window', 'VIRO') }

function Get-Task { Get-ScheduledTask -TaskPath '\' -TaskName 'VIRO Memory' -ErrorAction SilentlyContinue }

function Get-RunValue { (Get-ItemProperty $run -Name VIRO -ErrorAction SilentlyContinue).VIRO }

function Test-Installed {
    if (-not (Test-Path $program)) { throw "$program was not installed" }
    Invoke-Checked $program 'restore --all'
}

function Start-Viro($arguments) {
    $options = @{ FilePath = $program; PassThru = $true }
    if ($arguments) { $options.ArgumentList = $arguments }
    $viro = Start-Process @options
    # Without the handle, PowerShell cannot read the exit code later.
    $null = $viro.Handle
    $viro
}

# A killed process ends with another code, so 0 means VIRO closed the normal way.
function Test-Closed($viro, $by) {
    Wait-Until "VIRO still runs after $by." { $viro.HasExited }
    if ($viro.ExitCode -ne 0) { throw "$by did not close VIRO the normal way. It ended with $($viro.ExitCode)." }
}

function Test-Entries {
    $task = Get-Task
    if (-not $task) { throw 'The task VIRO Memory does not exist.' }
    if ($task.Principal.UserId -notin 'SYSTEM', 'S-1-5-18') { throw "The task runs as $($task.Principal.UserId), not as SYSTEM." }
    if ($task.Actions[0].Execute -ne $program) { throw "The task starts $($task.Actions[0].Execute), not $program." }
    $value = Get-RunValue
    if ($value -cne "`"$program`" --startup") { throw "The Run value is $value." }
}

# Starts VIRO, lets it make both entries, and closes its window to the tray.
function Start-InTray {
    # GitHub runs this elevated, and there WebView2 ignores the environment variable.
    $policy = 'HKLM:\Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments'
    $null = New-Item $policy -Force
    $null = New-ItemProperty $policy -Name viro.exe -Value '--remote-debugging-port=9222' -Force
    $viro = Start-Viro
    node (Join-Path $PSScriptRoot 'installed.mjs')
    if ($LASTEXITCODE -ne 0) { throw 'VIRO did not do what tests/installed.mjs asked.' }
    Test-Entries

    $views = { Get-CimInstance Win32_Process -Filter "Name = 'msedgewebview2.exe' AND ParentProcessId = $($viro.Id)" }
    if (-not (& $views)) { throw 'VIRO has no web view, so closing its window would prove nothing.' }
    $window = Get-Window
    if ($window -eq [IntPtr]::Zero) { throw 'VIRO has no window to close.' }
    $null = [Viro.User32]::PostMessage($window, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) # WM_CLOSE
    Wait-Until 'The window is still there after closing it.' { (Get-Window) -eq [IntPtr]::Zero }
    Wait-Until 'The web view is still running after closing the window.' { -not (& $views) }
    if ($viro.HasExited) { throw 'Closing the window ended VIRO, although close to the tray is on.' }
    $viro
}

function Test-NothingLeft {
    Wait-Until "$folder is still present after uninstalling." { -not (Test-Path $folder) }
    Wait-Until 'A viro process still runs after uninstalling.' { -not (Get-Process viro -ErrorAction SilentlyContinue) }
    if (Get-Task) { throw 'The task VIRO Memory is still there after uninstalling.' }
    if ($null -ne (Get-RunValue)) { throw 'The Run value is still there after uninstalling.' }
}

Invoke-Checked $nsis '/S'
Test-Installed
$viro = Start-InTray
Invoke-Checked $nsis '/S'
Test-Closed $viro 'installing over it'
Test-Entries
$viro = Start-Viro '--startup'
Start-Sleep -Seconds 5
if ($viro.HasExited) { throw 'viro.exe --startup ended by itself.' }
if ((Get-Window) -ne [IntPtr]::Zero) { throw 'viro.exe --startup opened a window.' }
Invoke-Checked (Join-Path $folder 'uninstall.exe') '/S'
Test-Closed $viro 'uninstalling'
Test-NothingLeft
'NSIS installer passed.'

Invoke-Checked 'msiexec.exe' "/i `"$msi`" /qn"
Test-Installed
$viro = Start-InTray
Invoke-Checked 'msiexec.exe' "/x `"$msi`" /qn"
Test-Closed $viro 'uninstalling'
Test-NothingLeft
'MSI installer passed.'
