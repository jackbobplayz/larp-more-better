# Records video memory and frame times of a running larp test build.
# Place this folder inside the LarpMoreBetter folder. Works in Windows PowerShell 5.1.
param(
    [ValidateSet('menu', 'use', 'load', 'area', 'reload', 'frames', 'restore', 'summarize')]
    [string]$Action = 'menu',
    [string]$Build = '',
    [string]$Run = '',
    [string]$Root = (Split-Path -Parent $PSScriptRoot)
)
$ErrorActionPreference = 'Stop'
$inv = [Globalization.CultureInfo]::InvariantCulture
$bin = Join-Path $Root 'bin'
$builds = Join-Path $PSScriptRoot 'builds'
$results = Join-Path $PSScriptRoot 'results'

function Get-Hash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant() }

# The launcher also starts larp.exe for short queries, so only its `run` command counts.
function Get-Game {
    @(Get-CimInstance Win32_Process -Filter "Name='larp.exe' OR Name='larp-znver5.exe'" |
        Where-Object { $_.CommandLine -match '\srun\s' -and $_.ExecutablePath })
}

function Assert-Closed {
    if ((Get-Game).Count -or (Get-Process -Name 'larp-launcher' -ErrorAction SilentlyContinue)) {
        throw 'Close the game and larp-launcher.exe first.'
    }
}

# Sets keys in the [overrides] section of lmb.toml and leaves every other line alone.
function Set-Overrides([string]$Text, [hashtable]$Values) {
    $lines = New-Object Collections.Generic.List[string]
    foreach ($line in ($Text -split "`r?`n")) { $lines.Add($line) }
    $start = -1
    for ($i = 0; $i -lt $lines.Count; $i++) { if ($lines[$i] -match '^\s*\[overrides\]\s*(#.*)?$') { $start = $i; break } }
    if ($start -lt 0) { $lines.Add('[overrides]'); $start = $lines.Count - 1 }
    foreach ($key in ($Values.Keys | Sort-Object)) {
        $entry = '{0} = "{1}"' -f $key, $Values[$key]
        $found = $false
        for ($i = $start + 1; $i -lt $lines.Count -and $lines[$i] -notmatch '^\s*\['; $i++) {
            if ($lines[$i] -match "^\s*$key\s*=") { $lines[$i] = $entry; $found = $true; break }
        }
        if (-not $found) { $lines.Insert($start + 1, $entry) }
    }
    $lines -join "`r`n"
}

function Use-Build([string]$Name) {
    $source = Join-Path (Join-Path $builds $Name) 'larp.exe'
    if (-not $Name -or -not (Test-Path -LiteralPath $source)) { throw "No build named '$Name' in $builds." }
    $toml = Join-Path $Root 'lmb.toml'
    if (-not (Test-Path -LiteralPath $toml)) { throw 'Open larp-launcher.exe once, choose the game folder and settings, close it, then try again.' }
    Assert-Closed
    $info = Get-Content -Raw -LiteralPath (Join-Path (Join-Path $builds $Name) 'build.json') | ConvertFrom-Json
    if ((Get-Hash $source) -ne $info.sha256) { throw "The $Name build is damaged. Unpack the test package again." }
    foreach ($file in @((Join-Path $bin 'larp.exe'), $toml)) {
        if (-not (Test-Path -LiteralPath "$file.before-test")) { Copy-Item -LiteralPath $file -Destination "$file.before-test" }
    }
    Copy-Item -LiteralPath $source -Destination (Join-Path $bin 'larp.exe') -Force
    # The test build is one x86-64-v3 program, so a Zen 5 PC must not pick larp-znver5.exe,
    # and the launcher only starts a program it does not know with LARP_ALLOW_CUSTOM_EXE.
    $values = @{ LARP_QA_REMOTE = '1'; LARP_CPU_VARIANT = 'x86-64-v3'; LARP_ALLOW_CUSTOM_EXE = '1' }
    # Switches another build in the package turns on are off in this one.
    foreach ($file in (Get-ChildItem -Path $builds -Filter 'build.json' -Recurse)) {
        $other = Get-Content -Raw -LiteralPath $file.FullName | ConvertFrom-Json
        foreach ($p in @($other.overrides.PSObject.Properties)) { if ($p) { $values[$p.Name] = '0' } }
    }
    foreach ($p in @($info.overrides.PSObject.Properties)) { if ($p) { $values[$p.Name] = [string]$p.Value } }
    $text = Set-Overrides ([IO.File]::ReadAllText($toml)) $values
    [IO.File]::WriteAllText($toml, $text, (New-Object Text.UTF8Encoding $false))
    Write-Host "Now using the $Name build ($($info.commit)). Start the game with larp-launcher.exe."
}

function Restore-Original {
    Assert-Closed
    foreach ($file in @((Join-Path $bin 'larp.exe'), (Join-Path $Root 'lmb.toml'))) {
        if (Test-Path -LiteralPath "$file.before-test") { Move-Item -LiteralPath "$file.before-test" -Destination $file -Force }
    }
    Write-Host 'The original program and settings are back.'
}

function Remove-Names([string]$Text) {
    foreach ($name in @($env:USERPROFILE, $env:USERNAME, $env:COMPUTERNAME)) {
        if ($name) {
            $Text = $Text -replace [regex]::Escape($name.Replace('\', '\\')), '<removed>'
            $Text = $Text -replace [regex]::Escape($name), '<removed>'
        }
    }
    $Text
}

function Write-Environment([string]$Dir, $Game, [string]$Test, [string]$Cache) {
    $exe = $Game.ExecutablePath
    $hash = Get-Hash $exe
    $label = 'unknown'; $commit = 'unknown'
    foreach ($file in (Get-ChildItem -Path $builds -Filter 'build.json' -Recurse -ErrorAction SilentlyContinue)) {
        $info = Get-Content -Raw -LiteralPath $file.FullName | ConvertFrom-Json
        if ($info.sha256 -eq $hash) { $label = $info.label; $commit = $info.commit }
    }
    $os = Get-CimInstance Win32_OperatingSystem
    $lines = @(
        "test: $Test", "build: $label", "commit: $commit", "running program sha256: $hash",
        "build matches the package: $($label -ne 'unknown')", "shader cache: $Cache",
        "time (UTC): $([DateTime]::UtcNow.ToString('s'))Z",
        "Windows: $($os.Caption) build $($os.BuildNumber)",
        "CPU: $((Get-CimInstance Win32_Processor | Select-Object -First 1).Name)",
        "RAM MiB: $([int]($os.TotalVisibleMemorySize / 1024))")
    foreach ($gpu in (Get-CimInstance Win32_VideoController)) { $lines += "GPU: $($gpu.Name), driver $($gpu.DriverVersion)" }
    $lines | Set-Content -LiteralPath (Join-Path $Dir 'environment.txt') -Encoding UTF8
    $toml = Join-Path $Root 'lmb.toml'
    if (Test-Path -LiteralPath $toml) {
        Remove-Names ([IO.File]::ReadAllText($toml)) | Set-Content -LiteralPath (Join-Path $Dir 'settings.txt') -Encoding UTF8
    }
    $label
}

function Get-Percentile([double[]]$Sorted, [double]$Share) {
    $Sorted[[Math]::Max(0, [int][Math]::Ceiling($Sorted.Count * $Share) - 1)]
}

function Get-Median($Values) { Get-Percentile ([double[]]@($Values | Sort-Object)) 0.5 }

function Write-Summary([string]$Dir, [string]$Test) {
    $rows = @(Import-Csv -LiteralPath (Join-Path $Dir 'vram_1s.csv') | ForEach-Object {
        [pscustomobject]@{ T = [int]$_.seconds; Screen = [int]$_.screen; Used = [double]::Parse($_.used_mib, $inv)
            Budget = [double]::Parse($_.budget_mib, $inv); Shared = [double]::Parse($_.shared_mib, $inv) }
    })
    $out = @("test: $Test")
    if ($rows.Count) {
        $over = @($rows | Where-Object { $_.Used -gt $_.Budget }).Count
        $out += 'video memory used: peak {0:0} MiB, median {1:0} MiB' -f ($rows.Used | Measure-Object -Maximum).Maximum, (Get-Median $rows.Used)
        $out += 'video memory budget: lowest {0:0} MiB; seconds over budget: {1}' -f ($rows.Budget | Measure-Object -Minimum).Minimum, $over
        $play = @($rows | Where-Object { $_.Screen -eq 5 })
        if ($play.Count) {
            $base = Get-Median @($play | Select-Object -First 30).Shared
            $peak = ($play.Shared | Measure-Object -Maximum).Maximum
            $out += 'shared memory in gameplay: first 30 s median {0:0} MiB, peak {1:0} MiB, growth {2:0} MiB' -f $base, $peak, ($peak - $base)
            $out += '  (normal upload buffers count as shared memory, so growth is the figure to compare, not zero)'
        }
        if ($Test -eq 'reload') {
            # One value per return to gameplay: the median of seconds 10 to 19 after it.
            $settled = @(); $begin = -1; $seenLoading = $true
            for ($i = 0; $i -lt $rows.Count; $i++) {
                if ($rows[$i].Screen -eq 3) { $seenLoading = $true; $begin = -1 }
                elseif ($rows[$i].Screen -eq 5) {
                    if ($begin -lt 0 -and $seenLoading) { $begin = $i; $seenLoading = $false }
                    if ($begin -ge 0 -and $i - $begin -eq 19) { $settled += Get-Median $rows[($begin + 10)..$i].Used; $begin = -1 }
                } else { $begin = -1 }
            }
            $out += "loads that reached 20 s of gameplay: $($settled.Count)"
            $out += 'used MiB after each load: ' + (($settled | ForEach-Object { $_.ToString('0', $inv) }) -join ', ')
            if ($settled.Count -ge 6) {
                $plateau = Get-Median $settled[2..4]
                $final = Get-Median @($settled | Select-Object -Last 3)
                $out += 'last 3 loads against loads 3 to 5: {0}%' -f (100 * ($final - $plateau) / $plateau).ToString('+0.00;-0.00;0.00', $inv)
            }
        }
    }
    $frames = @(Import-Csv -LiteralPath (Join-Path $Dir 'frames.csv') |
        Where-Object { $_.screen -eq '5' -and $_.focused -eq '1' -and $_.f10_open -eq '0' -and [int64]$_.interval_us -gt 0 } |
        ForEach-Object { [double]$_.interval_us / 1000 })
    if ($frames.Count) {
        $sorted = [double[]]@($frames | Sort-Object)
        $slow = @($sorted | Where-Object { $_ -gt 16.67 }).Count
        $out += 'gameplay frames: {0}; ms p50 {1}, p95 {2}, p99 {3}, longest {4}' -f $sorted.Count,
            (Get-Percentile $sorted 0.5).ToString('0.00', $inv), (Get-Percentile $sorted 0.95).ToString('0.00', $inv),
            (Get-Percentile $sorted 0.99).ToString('0.00', $inv), $sorted[-1].ToString('0.00', $inv)
        $out += 'frames over 16.67 ms: {0} ({1}%)' -f $slow, (100 * $slow / $sorted.Count).ToString('0.00', $inv)
    }
    $out | Set-Content -LiteralPath (Join-Path $Dir 'summary.txt') -Encoding UTF8
    $out | ForEach-Object { Write-Host $_ }
}

function Start-Recording([string]$Test) {
    $plan = @{
        load   = @(300, $false, 'Start this before the game. It records the first 5 minutes from game start. Load your save as usual.')
        area   = @(0, $true, 'Go to the heaviest area you know and move around for a few minutes.')
        reload = @(0, $true, 'Load the same save 50 times. Wait at least 20 seconds in gameplay after each load.')
        frames = @(600, $true, 'Play the same 10 minute route in both builds. Keep the game window in front.')
    }[$Test]
    $toml = Join-Path $Root 'lmb.toml'
    if (-not (Test-Path -LiteralPath $toml) -or -not (Select-String -LiteralPath $toml -Pattern '^\s*LARP_QA_REMOTE\s*=\s*"1"' -Quiet)) {
        throw 'Choose a build first with "use".'
    }
    $cache = Read-Host 'Has this build already been played on this PC with this driver? (y/n)'
    $cache = if ($cache -match '^[yY]') { 'warm' } else { 'cold' }
    Write-Host $plan[2]
    Write-Host 'Press Q in this window to stop early.'
    if ($Test -eq 'load' -and (Get-Game).Count) { throw 'Close the game first. This test must start before the game does.' }
    Write-Host 'Waiting for the game...'
    while (-not (Get-Game).Count) { Start-Sleep -Milliseconds 500 }
    $game = (Get-Game)[0]
    $dir = Join-Path $results ('{0}-{1}' -f (Get-Date -Format 'yyyyMMdd-HHmmss'), $Test)
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $label = Write-Environment $dir $game $Test $cache
    Add-Type -Path (Join-Path $PSScriptRoot 'Recorder.cs')
    $r = [LarpVramTest.Recorder]::Record("Local\LarpQaRemoteV1_$($game.ProcessId)", $game.ProcessId, $dir, $plan[0], $plan[1], $true)
    "recording ended: $($r.EndReason); frames: $($r.Frames); frames not seen: $($r.MissedFrames)" |
        Add-Content -LiteralPath (Join-Path $dir 'environment.txt') -Encoding UTF8
    if (-not $r.VramRows) { throw "Nothing was recorded: $($r.EndReason). Choose a build in this tool first, then start the game." }
    Write-Summary $dir $Test
    $zip = "$dir-$label.zip"
    Compress-Archive -Path (Join-Path $dir '*') -DestinationPath $zip -Force
    Write-Host "Send back this file: $zip"
}

if ($Action -eq 'menu') {
    $names = @(Get-ChildItem -LiteralPath $builds -Directory | ForEach-Object { $_.Name })
    Write-Host 'VRAM test'
    foreach ($n in $names) { Write-Host "  use $n     switch to the $n build" }
    Write-Host '  load       5 minutes from game start'
    Write-Host '  area       heaviest area, until you press Q'
    Write-Host '  reload     50 save loads, until you press Q'
    Write-Host '  frames     10 minutes of frame times'
    Write-Host '  restore    put the original program and settings back'
    $answer = (Read-Host 'Type a choice').Trim() -split '\s+'
    $Action = $answer[0]
    if ($answer.Count -gt 1) { $Build = $answer[1] }
}
switch ($Action) {
    'use' { Use-Build $Build }
    'restore' { Restore-Original }
    'summarize' { Write-Summary $Run ((Split-Path -Leaf $Run) -replace '^\d+-\d+-', '') }
    { $_ -in 'load', 'area', 'reload', 'frames' } { Start-Recording $Action }
    default { throw "Unknown choice '$Action'." }
}
