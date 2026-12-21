# Checks the recorder against a stand-in for the engine's state block. Windows only.
$ErrorActionPreference = 'Stop'
$inv = [Globalization.CultureInfo]::InvariantCulture
function Assert($Ok, [string]$What) { if (-not $Ok) { throw "FAILED: $What" }; Write-Host "ok: $What" }

$work = Join-Path ([IO.Path]::GetTempPath()) ('vram-test-' + [guid]::NewGuid())
$tool = Join-Path $work 'vram-test'
New-Item -ItemType Directory -Force -Path (Join-Path $work 'bin'), (Join-Path $tool 'builds\baseline') | Out-Null
Copy-Item (Join-Path $PSScriptRoot '*') $tool
$script = Join-Path $tool 'vram-test.ps1'

# Switching builds and back.
'old' | Set-Content (Join-Path $work 'bin\larp.exe')
$exe = Join-Path $tool 'builds\baseline\larp.exe'
'new' | Set-Content $exe
$hash = (Get-FileHash $exe -Algorithm SHA256).Hash.ToLowerInvariant()
@{ label = 'baseline'; commit = 'abc'; sha256 = $hash; overrides = @{} } | ConvertTo-Json | Set-Content (Join-Path $tool 'builds\baseline\build.json')
$candidate = Join-Path $tool 'builds\candidate'
New-Item -ItemType Directory -Force $candidate | Out-Null
Copy-Item $exe $candidate
@{ label = 'candidate'; commit = 'def'; sha256 = $hash; overrides = @{ LARP_NEW_SWITCH = '1' } } | ConvertTo-Json |
    Set-Content (Join-Path $candidate 'build.json')
$toml = Join-Path $work 'lmb.toml'
$before = "[display]`r`nvsync = true`r`n[overrides]`r`nLARP_CPU_VARIANT = `"znver5`"`r`n[mods]`r`nx = 1`r`n"
[IO.File]::WriteAllText($toml, $before)
& $script -Action use -Build baseline
$after = [IO.File]::ReadAllText($toml)
Assert ((Get-Content (Join-Path $work 'bin\larp.exe')) -eq 'new') 'the build is installed'
Assert ($after -match '(?s)\[overrides\].*LARP_QA_REMOTE = "1".*\[mods\]') 'recording is enabled inside [overrides]'
Assert ($after -match 'LARP_CPU_VARIANT = "x86-64-v3"' -and $after -notmatch 'znver5') 'the CPU choice is replaced'
Assert ($after -match 'vsync = true') 'other settings stay'
& $script -Action use -Build baseline
Assert ([IO.File]::ReadAllText($toml) -eq $after) 'a second switch changes nothing'
& $script -Action use -Build candidate
Assert ([IO.File]::ReadAllText($toml) -match 'LARP_NEW_SWITCH = "1"') 'the candidate turns its switch on'
& $script -Action use -Build baseline
Assert ([IO.File]::ReadAllText($toml) -eq $after) 'the baseline turns it off again'
& $script -Action restore
Assert ([IO.File]::ReadAllText($toml) -eq $before) 'restore puts the settings back'
Assert ((Get-Content (Join-Path $work 'bin\larp.exe')) -eq 'old') 'restore puts the program back'

# Recording from a stand-in publisher: 100 presents a second for 4 seconds.
Add-Type -Path (Join-Path $tool 'Recorder.cs')
Add-Type -TypeDefinition @'
using System; using System.IO.MemoryMappedFiles; using System.Threading;
public static class FakeEngine {
    public static Thread Start(string name) {
        var file = MemoryMappedFile.CreateNew(name, 4096); var v = file.CreateViewAccessor();
        var t = new Thread(() => {
            v.WriteArray(0, new byte[] { (byte)'L', (byte)'R', (byte)'Q', (byte)'A' }, 0, 4); v.Write(4, 1); v.Write(8, 4096);
            for (long n = 1; n <= 600; n++) {
                v.Write(0x10, n * 2 - 1); Thread.MemoryBarrier();
                v.Write(0x30, n); v.Write(0x40, n < 50 ? 3 : 5); v.Write(0x44, 1); v.Write(0xA8, n % 100 == 0 ? 25000 : 10000);
                v.Write(0xB0, 6000f); v.Write(0xB4, 7100f); v.Write(0xB8, 300f + n);
                Thread.MemoryBarrier(); v.Write(0x10, n * 2); Thread.Sleep(10);
            }
            GC.KeepAlive(file);
        });
        t.IsBackground = true; t.Start(); return t;
    }
}
'@
$run = Join-Path $work '20260101-000000-area'
New-Item -ItemType Directory $run | Out-Null
$name = "Local\LarpQaRemoteV1_test_$PID"
[FakeEngine]::Start($name) | Out-Null
$r = [LarpVramTest.Recorder]::Record($name, $PID, $run, 3, $true, $false)
Assert ($r.EndReason -eq 'time reached' -and $r.Frames -gt 100) "frames are recorded ($($r.Frames), missed $($r.MissedFrames))"
Assert ($r.MissedFrames -le $r.Frames * 0.02) 'almost no frame is missed'
$rows = @(Import-Csv (Join-Path $run 'vram_1s.csv'))
Assert ($rows.Count -in 3, 4 -and $rows[0].screen -eq '5' -and $rows[0].used_mib -eq '6000.0') 'one row a second, from gameplay on'
& $script -Action summarize -Run $run
$summary = Get-Content -Raw (Join-Path $run 'summary.txt')
Assert ($summary -match 'p50 10.00' -and $summary -match 'longest 25.00') 'percentiles'

# Reload figures: 8 loads, each 5 s of loading and 25 s of gameplay.
$run = Join-Path $work '20260101-000000-reload'
New-Item -ItemType Directory $run | Out-Null
'present_seq,unix_ms,interval_us,screen,focused,f10_open,draws,pipelines_making,fg_shown' | Set-Content (Join-Path $run 'frames.csv')
$t = 0
$lines = @('seconds,screen,used_mib,budget_mib,shared_mib')
foreach ($load in 1..8) {
    $used = if ($load -lt 3) { 5000 } elseif ($load -lt 6) { 6000 } else { 6060 }
    foreach ($s in 1..30) { $lines += "$t,$(if ($s -le 5) { 3 } else { 5 }),$used.0,7100.0,300.0"; $t++ }
}
$lines | Set-Content (Join-Path $run 'vram_1s.csv')
& $script -Action summarize -Run $run
$summary = Get-Content -Raw (Join-Path $run 'summary.txt')
Assert ($summary -match '20 s of gameplay: 8' -and $summary -match '\+1\.00%') 'reload growth against loads 3 to 5'
Remove-Item -Recurse -Force $work
Write-Host 'All checks passed.'
