# Measures what this fork of Smooth costs: the file on disk, and memory and processor time while it sits still.
#
#   powershell -ExecutionPolicy Bypass -File scripts\measure.ps1
#       Measures target\release\smooth.exe started with --try (beside the taskbar, no keys taken) on a fresh data
#       folder, so the numbers do not depend on your own settings, clipboard or pictures.
#   powershell -ExecutionPolicy Bypass -File scripts\measure.ps1 -Mode ""
#       Measures the real thing (the taskbar hides while it runs; it comes back on --quit).
#   ... -Exe target\fast\smooth.exe       measures another build.
#   ... -DataDir C:\some\Smooth           starts with that folder copied to a temporary place first (your own settings).
#
# How it measures: waits 28 s for the start and the first background refresh to settle, then reads memory and processor time once a second for a 12 s window.
# Memory is the median over the window (a wallpaper change or an icon being loaded only moves the peak). Processor
# time is the average of the seconds in the window, with the busiest second left out, so a single burst does not
# decide the verdict.
#
# Exit code 0 when every budget holds, 1 when one is broken. The budgets are the ones written in docs/PERFORMANCE.md;
# change both together, on purpose.
param(
    [string]$Exe = "target\release\smooth.exe",
    [string]$Mode = "--try",
    [string]$DataDir = "",
    [int]$SettleSeconds = 28,
    [int]$WindowSeconds = 12,
    [double]$MaxExeMB = 4.5,
    [double]$MaxPrivateMB = 36.0,
    [double]$MaxIdleCorePercent = 3.5
)
$ErrorActionPreference = "Stop"

$exePath = (Resolve-Path $Exe).Path
$exeInfo = Get-Item $exePath
$sizeMB = $exeInfo.Length / 1MB
$before = @(Get-Process -Name smooth -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })

$home2 = Join-Path $env:TEMP ("smooth-measure-" + [guid]::NewGuid().ToString("N"))
if ($DataDir) {
    Copy-Item -Recurse -Force $DataDir $home2
} else {
    New-Item -ItemType Directory -Force $home2 | Out-Null
}
$oldHome = $env:SMOOTH_HOME
$env:SMOOTH_HOME = $home2
$arguments = @()
if ($Mode) { $arguments += $Mode }
Start-Process -FilePath $exePath -ArgumentList $arguments -RedirectStandardError (Join-Path $home2 "measure.err") -RedirectStandardOutput (Join-Path $home2 "measure.out") | Out-Null

$ok = $true
function Check([string]$name, [double]$value, [double]$max, [string]$unit, [string]$fmt) {
    $pass = $value -le $max
    if (-not $pass) { $script:ok = $false }
    "{0,-26} {1,10} {2,-14} (budget <= {3} {2})  {4}" -f $name, ($fmt -f $value), $unit, $max, $(if ($pass) { "ok" } else { "OVER" })
}
function Live {
    @(Get-Process -Name smooth -ErrorAction SilentlyContinue | Where-Object { $before -notcontains $_.Id })
}

try {
    Start-Sleep -Seconds $SettleSeconds
    $live = Live
    if ($live.Count -eq 0) {
        Write-Host "Smooth is not running: it ended or never started." -ForegroundColor Red
        exit 2
    }
    $privates = @()
    $worksets = @()
    $steps = @()
    $prevCpu = ($live | Measure-Object CPU -Sum).Sum
    for ($i = 0; $i -lt $WindowSeconds; $i++) {
        Start-Sleep -Seconds 1
        $live = Live
        if ($live.Count -eq 0) { break }
        $privates += (($live | Measure-Object PrivateMemorySize64 -Sum).Sum) / 1MB
        $worksets += (($live | Measure-Object WorkingSet64 -Sum).Sum) / 1MB
        $cpuNow = ($live | Measure-Object CPU -Sum).Sum
        $steps += ($cpuNow - $prevCpu)
        $prevCpu = $cpuNow
        $lastProcesses = $live.Count
    }
    if ($privates.Count -eq 0) {
        Write-Host "Smooth ended while being measured." -ForegroundColor Red
        exit 2
    }
    # The busiest second is left out: one notification, tray icon or wallpaper change should not decide the verdict.
    $cpuAll = ($steps | Measure-Object -Sum).Sum
    $cpuPeak = ($steps | Measure-Object -Maximum).Maximum
    $quiet = @($steps | Sort-Object)
    if ($quiet.Count -gt 1) { $quiet = @($quiet[0..($quiet.Count - 2)]) }
    $cpuUsed = ($quiet | Measure-Object -Sum).Sum
    $core = if ($quiet.Count -gt 0) { [math]::Round($cpuUsed / $quiet.Count * 100.0, 2) } else { 0.0 }
    $sortedP = @($privates | Sort-Object)
    $sortedW = @($worksets | Sort-Object)
    $medianP = $sortedP[[int]($sortedP.Count / 2)]
    $medianW = $sortedW[[int]($sortedW.Count / 2)]
    $peakP = ($privates | Measure-Object -Maximum).Maximum

    "Smooth: $exePath"
    "Mode:   $(if ($Mode) { $Mode } else { '(normal)' })   data: $(if ($DataDir) { "copy of $DataDir" } else { 'fresh folder' })   built: $($exeInfo.LastWriteTime.ToString('yyyy-MM-dd HH:mm'))"
    ""
    Check "Program file" $sizeMB $MaxExeMB "MiB" "{0:N2}"
    Check "Private memory, idle" $medianP $MaxPrivateMB "MiB" "{0:N1}"
    "  over the ${WindowSeconds}s window: median {0:N1} MiB, peak {1:N1} MiB, low {2:N1} MiB" -f $medianP, $peakP, $sortedP[0]
    "  working set (resident pages, the system may trim): median {0:N1} MiB" -f $medianW
    Check "Processor, idle" $core $MaxIdleCorePercent "% of 1 core" "{0:N2}"
    "  {0} seconds sampled: {1:N2} s of processor time in all, busiest second {2:N2} s (left out); {3} process(es) at the end" -f $steps.Count, $cpuAll, $cpuPeak, $lastProcesses
    ""
    if ($ok) { Write-Host "All budgets hold." -ForegroundColor Green } else { Write-Host "A budget is broken: look at the OVER lines." -ForegroundColor Red }
} finally {
    # Quit only what this script started, with the same data folder so it reaches that copy.
    $env:SMOOTH_HOME = $home2
    & $exePath --quit 2>$null | Out-Null
    Start-Sleep -Milliseconds 1200
    Live | Where-Object { $_.Path -eq $exePath } | ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
    $env:SMOOTH_HOME = $oldHome
    Start-Sleep -Milliseconds 300
    Remove-Item -Recurse -Force $home2 -ErrorAction SilentlyContinue
}
if ($ok) { exit 0 } else { exit 1 }
