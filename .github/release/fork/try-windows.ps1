# Installs a fork's Windows app on a clean machine (`.github/workflows/release-fork.yml`).
#   -Mode start    the setup installs, and the app opens a window and starts its own server
#   -Mode update   the older setup in -App installs, and the app updates itself to -Version
param(
    [Parameter(Mandatory)] [ValidateSet('start', 'update')] [string] $Mode,
    [Parameter(Mandatory)] [string] $App,
    [Parameter(Mandatory)] [string] $Version,
    [Parameter(Mandatory)] [string] $Shots
)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $Shots | Out-Null
$dir = Join-Path $env:LOCALAPPDATA 'Programs\opencode-try'
$exe = Join-Path $dir 'opencode-desktop.exe'

function Save-Screen([string] $Name) {
    Add-Type -AssemblyName System.Windows.Forms, System.Drawing
    $area = [Windows.Forms.SystemInformation]::VirtualScreen
    $image = [Drawing.Bitmap]::new($area.Width, $area.Height)
    [Drawing.Graphics]::FromImage($image).CopyFromScreen($area.Location, [Drawing.Point]::Empty, $area.Size)
    $image.Save((Join-Path $Shots "$Name.png"))
}
function Wait-Until([int] $Seconds, [string] $What, [scriptblock] $Test) {
    $end = (Get-Date).AddSeconds($Seconds)
    while (-not (& $Test)) {
        if ((Get-Date) -gt $end) {
            Save-Screen "$Mode-failed"
            Get-CimInstance Win32_Process | Where-Object Name -Like 'opencode*' | Format-List ProcessId, CommandLine | Out-Host
            Get-ChildItem $Shots -Filter *.log | ForEach-Object { Get-Content $_ -Tail 60 | Out-Host }
            throw $What
        }
        Start-Sleep 2
    }
}
function Get-Version { if ((& $exe --version 2>$null | Out-String) -match '0\.0\.0-dev-[0-9.]+') { $Matches[0] } }
function Test-Window { [bool](Get-Process opencode-desktop -ErrorAction SilentlyContinue | Where-Object MainWindowHandle -NE 0) }
function Test-Server { [bool](Get-CimInstance Win32_Process | Where-Object { $_.Name -like 'opencode*' -and $_.Name -ne 'opencode-desktop.exe' -and $_.CommandLine -match ' serve' }) }

$setup = Start-Process (Join-Path $App 'OpenCode-windows-x64-setup.exe') -ArgumentList '--silent', '--dir', $dir, '--log', (Join-Path $Shots 'setup.log') -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "the setup ended with $($setup.ExitCode)" }
$before = Get-Version
Write-Host "installed $before"
if ($Mode -eq 'start' -and $before -ne $Version) { throw "the app is $before, not $Version" }
if ($Mode -eq 'update') { $env:OPENCODE_RUNE_AUTO_INSTALL_ON_READY = '1' }
Start-Process $exe -RedirectStandardError (Join-Path $Shots 'app.log')
Wait-Until 90 'the app opened no window' { Test-Window }
if ($Mode -eq 'start') {
    Wait-Until 90 'the app started no server' { Test-Server }
} else {
    Wait-Until 420 "the app didn't update itself from $before to $Version" { (Get-Version) -eq $Version }
    Wait-Until 90 "the updated app didn't open again" { Test-Window }
}
Start-Sleep 15
if (-not (Test-Window)) { throw 'the app closed' }
Save-Screen $Mode
Write-Host "${Mode}: ok ($before -> $(Get-Version))"
