<#
.SYNOPSIS
    Runs check_arms_run.ps1 against synthetic run directories, one declared rule per case.

.DESCRIPTION
    The checker's bars are the reason a comparison round can be read at all, and a bar that stops
    biting looks exactly like a bar that passed: no output, exit 0. Each case here writes a run
    directory that is internally consistent - rows.csv plus the evidence files the checker reads -
    then breaks one thing and asserts that the checker refuses it for that reason, or accepts it
    where the declared rule says it must.

    No server and no generator run here. These are files: the point is what the checker does with
    them, not what the box measures. A case failing means the acceptance rules and this script
    disagree, and the checker's output for that case is printed in full.

    Two assertions cover the summary statistic rather than a refusal: the checker's table and the
    driver's own helper must print the same median for the same rows. The 4-of-5 bar admits an even
    number of usable reps, where a second definition would quietly print another number.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\tests\check_arms_run_fixtures.ps1
    # every case; exit 0 means the checker still enforces what it claims to
#>
[CmdletBinding()]
param(
    [string]$WorkDir = '',
    [string]$Checker = ''
)

$ErrorActionPreference = 'Stop'

if (-not $Checker) { $Checker = Join-Path (Split-Path -Parent $PSScriptRoot) 'check_arms_run.ps1' }
if (-not (Test-Path $Checker)) {
    Write-Host ("checker not found: {0}" -f $Checker) -ForegroundColor Red
    exit 2
}
# The checker dot-sources load_arm.ps1 from its own directory for the one median definition, so a
# copy passed to -Checker has to bring that file along; without this the first case aborts inside
# PowerShell and reads as a suite bug instead of a missing companion file.
$checkerLib = Join-Path (Split-Path -Parent $Checker) 'load_arm.ps1'
if (-not (Test-Path $checkerLib)) {
    Write-Host ("checker directory has no load_arm.ps1: {0}" -f $checkerLib) -ForegroundColor Red
    Write-Host '  a checker copy used with -Checker must sit beside the library it dot-sources'
    exit 2
}
if (-not $WorkDir) {
    $WorkDir = Join-Path (Split-Path -Parent (Split-Path -Parent $PSScriptRoot)) 'target\check-arms-fixtures'
}
# The fixtures are this script's own scratch: every run starts from an empty directory so a stale
# case cannot make the next one pass.
if (Test-Path $WorkDir) { Remove-Item -Recurse -Force $WorkDir }
New-Item -ItemType Directory -Path $WorkDir | Out-Null

$sha = @{
    aether      = ('a' * 64)
    aether_self = ('a' * 64)
    actix       = ('b' * 64)
    axum        = ('c' * 64)
    null        = ('d' * 64)
    loadgen     = ('e' * 64)
    # The cell round's two programs: the four counted labels share one instrumented binary, and the
    # counter-off control is a different build of the same source.
    aether_flat = ('f' * 64)
    aether_base = ('2' * 64)
    aether_nid  = ('2' * 64)
    aether_nct  = ('2' * 64)
    aether_norm = ('2' * 64)
}

function New-SyntheticRound {
    param(
        [Parameter(Mandatory)][string]$Dir,
        [string[]]$Arms = @('aether', 'aether_self', 'actix', 'axum', 'null'),
        [int[]]$Conns = @(8, 64),
        [int]$Reps = 5,
        [double]$Rate = 1000,
        [int]$Duration = 2,
        # One arm's latency scaled, so a fixture can carry a delta that clears a zero-width band.
        [string]$SlowArm = '',
        [double]$SlowFactor = 1.0,
        # The four cells' p50/p99 offsets. The defaults are the declared experiment's expected
        # answer (-20/-10/-35 us), so the factorial's four effects are -20, -10, -35 and -5 us;
        # passing all zeros makes every effect zero, which must print as "not resolved".
        [hashtable]$CellOffsets = @{ base = 0; nid = -20; nct = -10; norm = -35 },
        # Per-rep jitter in us, applied as jitter*(rep-3) so the median rep (3) is untouched and the
        # five reps span 4*jitter. This is the knob behind the rep-range floor: a round whose arms
        # scatter between reps has a wide floor no matter how tight the aether/aether_self band is.
        [int]$RepJitter = 0,
        [double]$AllocsPerReq = 62.0,
        [double]$CtxPerReq = 0.5
    )

    $cellOf = @{ aether_flat = 'base'; aether_base = 'base'; aether_nid = 'nid'; aether_nct = 'nct'; aether_norm = 'norm' }
    $countedArms = @('aether_base', 'aether_nid', 'aether_nct', 'aether_norm')
    $inv = [System.Globalization.CultureInfo]::InvariantCulture
    New-Item -ItemType Directory -Path $Dir | Out-Null
    $rows = New-Object System.Collections.Generic.List[object]
    foreach ($conn in $Conns) {
        foreach ($rep in 1..$Reps) {
            foreach ($arm in $Arms) {
                # Every number below appears both in rows.csv and in the evidence file, because that
                # agreement is one of the rules under test.
                $cell = $cellOf[$arm]
                $offset = 0
                if ($cell -and $CellOffsets.ContainsKey($cell)) { $offset = [int]$CellOffsets[$cell] }
                $p50 = 250 + $rep + $offset + ($RepJitter * ($rep - 3))
                $p99 = 560 + $rep + $offset + ($RepJitter * ($rep - 3))
                if ($SlowArm -and $arm -eq $SlowArm) {
                    $p50 = [int]($p50 * $SlowFactor)
                    $p99 = [int]($p99 * $SlowFactor)
                }
                $rps = $Rate
                $completed = [int]($Rate * $Duration)
                $perConn = [int]($Rate / $conn)
                $stem = "{0}_c{1}-r{2}_{3}" -f $arm, $conn, $Rate, $rep
                $text = @(
                    ("openloop-loadgen: target=http://127.0.0.1:3311/health rate={0}/s duration={1}s connections={2} per_conn={3}/s client_threads=4 expect=yes" -f $Rate, $Duration, $conn, $perConn),
                    ("scheduled={0} started={0} completed={0} failed=0 mismatch=0" -f $completed),
                    'lag_us: p50=12 p95=40 p99=90 max=300',
                    ("latency_us: p50={0} p95=400 p99={1} max=900" -f $p50, $p99),
                    ("wall_s=2.001 achieved_rps={0}" -f $rps),
                    'result: PASS'
                ) -join "`r`n"
                Set-Content -Path (Join-Path $Dir "${stem}_load.txt") -Value $text -Encoding Ascii
                # Only a cell arm states a cell; every other arm's banner is the two lines the real
                # driver's arms print. Any text at this path would satisfy an existence test, so the
                # fixture writes the shape the checker actually parses.
                $bannerLines = @()
                if ($cell) { $bannerLines += ("Variant: {0}" -f $cell) }
                $bannerLines += @('http://0.0.0.0:3311', 'Workers     : 8 (AETHER_WORKERS unset, defaulted)')
                Set-Content -Path (Join-Path $Dir "${stem}_banner.txt") -Value $bannerLines -Encoding Ascii
                Set-Content -Path (Join-Path $Dir "${stem}_stderr.txt") -Value '' -Encoding Ascii
                # The raw counters behind the row's cpu/req and peak_MB: the row claims 150 us/req
                # and 6.5 MB, so the record has to re-derive exactly that from the completed count
                # this fixture gave the rep. A ladder rung has a different completed count, which is
                # why the seconds are computed rather than written as a constant.
                $cpuSeconds = (150.0 * $completed) / 1e6
                $ctxSwitches = [double]$completed * $CtxPerReq
                Set-Content -Path (Join-Path $Dir "${stem}_counters.txt") -Value @(
                    ("cpu_seconds={0}" -f $cpuSeconds.ToString('R', $inv)),
                    ("peak_working_set_bytes={0}" -f ([double](6.5 * 1MB)).ToString('R', $inv)),
                    ("ctx_switches={0}" -f $ctxSwitches.ToString('R', $inv))
                ) -Encoding Ascii
                # The allocator's two readings exist only for the counted build, exactly as the real
                # driver writes them: the control and the shipped arm have no instrument.
                $allocsDelta = $null
                $allocsRatio = $null
                if ($countedArms -contains $arm) {
                    $allocsDelta = [double]$completed * $AllocsPerReq
                    $allocsRatio = [math]::Round($allocsDelta / $completed, 3)
                    Set-Content -Path (Join-Path $Dir "${stem}_alloc.txt") -Value @(
                        'allocs_before=1000',
                        ("allocs_after={0}" -f ($allocsDelta + 1000).ToString('R', $inv)),
                        ("completed={0}" -f $completed)
                    ) -Encoding Ascii
                }
                $rows.Add([pscustomobject]@{
                        Arm           = $arm
                        Rep           = "$rep"
                        Exit          = '0'
                        Utc           = ("2026-11-09T10:{0:00}:00Z" -f $rep)
                        Shape         = 'winherit/anone'
                        Rps           = "$rps"
                        P50           = "$p50"
                        P99           = "$p99"
                        Completed     = "$completed"
                        Failed        = '0'
                        Mismatch      = '0'
                        UsCpu         = '150.0'
                        PeakRssMb     = '6.5'
                        Result        = 'PASS'
                        BannerWorkers = '8'
                        HostCpu       = '80.0'
                        Variant       = $(if ($cell) { $cell } else { 'n/a' })
                        Allocs        = $allocsDelta
                        AllocsPerReq  = $allocsRatio
                        CtxSwitch     = $ctxSwitches
                        CtxSwitchPerReq = [math]::Round($ctxSwitches / $completed, 3)
                        Usable        = 'True'
                        Connections   = "$conn"
                        OfferedRate   = "$Rate"
                    })
            }
        }
    }
    $rows | Export-Csv -Path (Join-Path $Dir 'rows.csv') -NoTypeInformation -Encoding UTF8
    # One line per arm that ran, in the order it ran, plus the generator: a round names no program
    # it did not run, and a cell round's ten labels each need their own line.
    $lines = @()
    foreach ($name in (@($Arms) + @('loadgen'))) {
        $lines += ("{0}|{1}|12345|2026-11-09T10:00:00Z|{2}" -f
            $name, $sha[$name], (Join-Path $Dir "$name.exe"))
    }
    Set-Content -Path (Join-Path $Dir 'binaries.txt') -Value $lines -Encoding Ascii
}

function Copy-Round {
    param([string]$From, [string]$Name)
    $to = Join-Path $WorkDir $Name
    Copy-Item -Path $From -Destination $to -Recurse
    return $to
}

function Set-Rows {
    param([string]$Dir, [scriptblock]$Where, [hashtable]$Values)
    $all = Import-Csv (Join-Path $Dir 'rows.csv')
    foreach ($r in $all) {
        # The filter takes the row as its parameter; a filter written against $_ would silently match
        # nothing here, and every case built on it would test an unmodified round.
        if (& $Where $r) {
            foreach ($key in $Values.Keys) { $r.$key = $Values[$key] }
        }
    }
    $all | Export-Csv -Path (Join-Path $Dir 'rows.csv') -NoTypeInformation -Encoding UTF8
}

function Set-Evidence {
    param([string]$Path, [string]$Pattern, [string]$Replacement)
    $text = Get-Content -Path $Path -Raw
    if ($text -notmatch $Pattern) { throw ("fixture setup: pattern '{0}' not in {1}" -f $Pattern, $Path) }
    Set-Content -Path $Path -Value ($text -replace $Pattern, $Replacement) -Encoding Ascii
}

$results = New-Object System.Collections.Generic.List[object]

function Invoke-Assert {
    param([string]$Name, [bool]$Ok, [string]$Why = '')
    $results.Add([pscustomobject]@{ Name = $Name; Ok = $Ok; Why = $Why; Out = '' })
    Write-Host ("{0}  {1}" -f $(if ($Ok) { 'PASS' } else { 'FAIL' }), $Name) -ForegroundColor $(if ($Ok) { 'Gray' } else { 'Red' })
    if (-not $Ok -and $Why) { Write-Host ("        {0}" -f $Why) -ForegroundColor Red }
}

function Invoke-Case {
    param(
        [Parameter(Mandatory)][string]$Name,
        [Parameter(Mandatory)][string]$Dir,
        [string[]]$Arms,
        [int]$Expect = 0,
        # Every pattern has to match, so one case can pin several numbers a single run printed -
        # the factorial's four effects, for instance, without running the checker four times.
        [string[]]$Match = @(),
        [string[]]$NotMatch = @()
    )
    $psArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $Checker, '-RunDir', $Dir)
    if ($Arms) { $psArgs += @('-Arms', ($Arms -join ',')) }
    $out = & powershell.exe @psArgs 2>&1 | Out-String
    $code = $LASTEXITCODE
    $why = @()
    # Case-sensitive on both sides: PowerShell's -match is not, and a negative assertion on the
    # word CANDIDATE must not be satisfied by lower-case prose about candidates.
    $regex = [System.Text.RegularExpressions.RegexOptions]::None
    if ($code -ne $Expect) { $why += ("exit {0}, wanted {1}" -f $code, $Expect) }
    foreach ($pat in @($Match)) {
        if ($pat -and -not [regex]::IsMatch($out, $pat, $regex)) { $why += ("no match for '{0}'" -f $pat) }
    }
    foreach ($pat in @($NotMatch)) {
        if ($pat -and [regex]::IsMatch($out, $pat, $regex)) { $why += ("unwanted match for '{0}'" -f $pat) }
    }
    $ok = $why.Count -eq 0
    $results.Add([pscustomobject]@{ Name = $Name; Ok = $ok; Why = ($why -join '; '); Out = $out })
    Write-Host ("{0}  {1}" -f $(if ($ok) { 'PASS' } else { 'FAIL' }), $Name) -ForegroundColor $(if ($ok) { 'Gray' } else { 'Red' })
    if (-not $ok) {
        foreach ($w in $why) { Write-Host ("        {0}" -f $w) -ForegroundColor Red }
        Write-Host '        checker output:' -ForegroundColor DarkGray
        foreach ($line in ($out -split "`r?`n")) { Write-Host ("        | {0}" -f $line) -ForegroundColor DarkGray }
    }
}

# --- the base round every case is a mutation of ------------------------------------------------
$base = Join-Path $WorkDir 'base'
New-SyntheticRound -Dir $base
Invoke-Case -Name 'a consistent round is accepted and its medians printed' -Dir $base -Expect 0 -Match 'medians of usable reps'

# --- rejection accounting ----------------------------------------------------------------------
$d = Copy-Round -From $base -Name 'one-rejection'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether' -and $r.Connections -eq '8' -and $r.Rep -eq '1' } `
    -Values @{ Exit = '2'; Result = 'NOT-DELIVERED'; Usable = 'False' }
Set-Evidence -Path (Join-Path $d 'aether_c8-r1000_1_load.txt') `
    -Pattern 'result: PASS' -Replacement 'result: NOT-DELIVERED - answered 999 of 1000/s'
Invoke-Case -Name 'one rejected row is absorbed by the 4-of-5 bar' -Dir $d -Expect 0 -Match '1/25 rejected'

# --- one median definition for both tables -----------------------------------------------------
# This round leaves aether@8 with four usable reps, whose p50 values are 251, 253, 254 and 255. An
# even count has no single middle value, so the median is the mean of the two middles (253.5). The
# checker's table and the driver's table are produced by different programs; both must show that
# number, not the lower-middle 253 and not an integer-rounded 254.
Invoke-Case -Name 'four usable reps are summarised by the two-middle median' -Dir $d -Expect 0 `
    -Match 'aether\s+8\s+4\s+1000\.0\s+253\.5'
. (Join-Path (Split-Path -Parent $PSScriptRoot) 'load_arm.ps1')
$four = @(@{ P50 = '251' }, @{ P50 = '253' }, @{ P50 = '254' }, @{ P50 = '255' })
$gotFour = Get-ArmMedian $four 'P50'
Invoke-Assert -Name 'the driver helper reports that same two-middle median' -Ok ($gotFour -eq 253.5) `
    -Why ("Get-ArmMedian returned {0}, wanted 253.5" -f $gotFour)
$five = @(@{ P50 = '251' }, @{ P50 = '253' }, @{ P50 = '254' }, @{ P50 = '255' }, @{ P50 = '256' })
$gotFive = Get-ArmMedian $five 'P50'
Invoke-Assert -Name 'the driver helper still reports the middle of an odd count' -Ok ($gotFive -eq 254) `
    -Why ("Get-ArmMedian returned {0}, wanted 254" -f $gotFive)

$d = Copy-Round -From $base -Name 'two-rejections'
Set-Rows -Dir $d -Where { param($r) $r.Connections -eq '8' -and $r.Rep -eq '1' -and ($r.Arm -eq 'aether' -or $r.Arm -eq 'actix') } `
    -Values @{ Exit = '2'; Result = 'NOT-DELIVERED'; Usable = 'False' }
foreach ($stem in @('aether_c8-r1000_1', 'actix_c8-r1000_1')) {
    Set-Evidence -Path (Join-Path $d "${stem}_load.txt") `
        -Pattern 'result: PASS' -Replacement 'result: NOT-DELIVERED - answered 999 of 1000/s'
}
Invoke-Case -Name 'two rejected rows make the block unreadable' -Dir $d -Expect 1 -Match 're-run the block whole'

$d = Copy-Round -From $base -Name 'exit-verdict-disagree'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether' -and $r.Connections -eq '8' -and $r.Rep -eq '2' } `
    -Values @{ Exit = '0'; Result = 'NOT-DELIVERED'; Usable = 'False' }
Set-Evidence -Path (Join-Path $d 'aether_c8-r1000_2_load.txt') `
    -Pattern 'result: PASS' -Replacement 'result: NOT-DELIVERED - answered 999 of 1000/s'
Invoke-Case -Name 'exit 0 with a NOT-DELIVERED verdict is refused' -Dir $d -Expect 1 -Match 'exit code and its own result disagree'

$d = Copy-Round -From $base -Name 'usable-column-lies'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'null' -and $r.Connections -eq '64' -and $r.Rep -eq '3' } `
    -Values @{ Exit = '2'; Result = 'NOT-DELIVERED'; Usable = 'True' }
Set-Evidence -Path (Join-Path $d 'null_c64-r1000_3_load.txt') `
    -Pattern 'result: PASS' -Replacement 'result: NOT-DELIVERED - answered 999 of 1000/s'
Invoke-Case -Name 'a Usable column that contradicts its row is refused' -Dir $d -Expect 1 -Match 'usability is re-derived'

# --- the row must be the rep its evidence describes -------------------------------------------
$d = Copy-Round -From $base -Name 'rps-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'axum' -and $r.Connections -eq '8' -and $r.Rep -eq '4' } -Values @{ Rps = '1050' }
Invoke-Case -Name 'an edited Rps that its evidence does not carry is refused' -Dir $d -Expect 1 -Match 'disagree'

$d = Copy-Round -From $base -Name 'utc-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'actix' -and $r.Connections -eq '64' -and $r.Rep -eq '2' } -Values @{ Utc = 'yesterday' }
Invoke-Case -Name 'an unparseable Utc is refused' -Dir $d -Expect 1 -Match 'is not a timestamp'

$d = Copy-Round -From $base -Name 'missing-evidence'
Remove-Item (Join-Path $d 'axum_c8-r1000_2_load.txt')
Invoke-Case -Name 'a missing evidence file is refused' -Dir $d -Expect 1 -Match 'is missing'

# --- the row's worker count has to be the one its own banner reports ---------------------------
$d = Copy-Round -From $base -Name 'banner-worker-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether' -and $r.Connections -eq '64' -and $r.Rep -eq '2' } `
    -Values @{ BannerWorkers = '7' }
Invoke-Case -Name 'a BannerWorkers the arm banner does not report is refused' -Dir $d -Expect 1 -Match 'banner reports'

$d = Copy-Round -From $base -Name 'banner-missing'
Remove-Item (Join-Path $d 'actix_c64-r1000_3_banner.txt')
Invoke-Case -Name 'a missing startup banner is refused' -Dir $d -Expect 1 -Match 'startup banner'

$d = Copy-Round -From $base -Name 'banner-not-a-banner'
Set-Content -Path (Join-Path $d 'axum_c8-r1000_1_banner.txt') -Value 'starting up' -Encoding Ascii
Invoke-Case -Name 'a file at the banner path that is not a banner is refused' -Dir $d -Expect 1 -Match 'not an arm banner'

# --- a silent arm is part of what makes a rep clean -------------------------------------------
$d = Copy-Round -From $base -Name 'stderr-noisy'
Set-Content -Path (Join-Path $d 'aether_c8-r1000_2_stderr.txt') -Value @(
    "thread 'aether-worker-3' panicked at src/loop.rs:118:",
    'attempt to subtract with overflow'
) -Encoding Ascii
Invoke-Case -Name 'an arm that wrote to stderr is refused, quoting its first line' -Dir $d -Expect 1 `
    -Match "the arm wrote to stderr while it was measured: 'thread 'aether-worker-3' panicked at src/loop.rs:118:'"

$d = Copy-Round -From $base -Name 'stderr-blank-lines'
Set-Content -Path (Join-Path $d 'null_c64-r1000_5_stderr.txt') -Value "`r`n`r`n" -Encoding Ascii
Invoke-Case -Name 'blank lines in a stderr capture are not a message' -Dir $d -Expect 0 -Match 'medians of usable reps'

$d = Copy-Round -From $base -Name 'stderr-missing'
Remove-Item (Join-Path $d 'null_c64-r1000_4_stderr.txt')
Invoke-Case -Name 'a missing stderr capture is refused' -Dir $d -Expect 1 -Match 'stderr capture'

# --- cpu/req and peak_MB have to be the counters the arm actually read ------------------------
$d = Copy-Round -From $base -Name 'counters-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'actix' -and $r.Connections -eq '8' -and $r.Rep -eq '3' } `
    -Values @{ UsCpu = '120.0' }
Invoke-Case -Name 'a cpu/req its own counters do not give is refused' -Dir $d -Expect 1 -Match 'counters give'

$d = Copy-Round -From $base -Name 'counters-missing'
Remove-Item (Join-Path $d 'axum_c64-r1000_5_counters.txt')
Invoke-Case -Name 'a missing counter record is refused' -Dir $d -Expect 1 -Match 'counter record'

$d = Copy-Round -From $base -Name 'counters-unreadable'
Set-Content -Path (Join-Path $d 'aether_self_c8-r1000_1_counters.txt') -Value 'measurement lost' -Encoding Ascii
Invoke-Case -Name 'a counter record with no counters in it is refused' -Dir $d -Expect 1 -Match 'have no source'

# --- one block is one comparison ---------------------------------------------------------------
$d = Copy-Round -From $base -Name 'cross-arm-rate'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'axum' -and $r.Connections -eq '8' } -Values @{ OfferedRate = '2000' }
foreach ($rep in 1..5) {
    foreach ($ext in @('banner', 'stderr', 'load', 'counters')) {
        Move-Item (Join-Path $d "axum_c8-r1000_${rep}_${ext}.txt") (Join-Path $d "axum_c8-r2000_${rep}_${ext}.txt")
    }
    Set-Evidence -Path (Join-Path $d "axum_c8-r2000_${rep}_load.txt") `
        -Pattern 'rate=1000/s' -Replacement 'rate=2000/s'
}
Invoke-Case -Name 'arms offered different rates in one block are refused' -Dir $d -Expect 1 -Match 'arms were offered rates'

$d = Copy-Round -From $base -Name 'duration-tamper'
Set-Evidence -Path (Join-Path $d 'aether_c8-r1000_3_load.txt') `
    -Pattern 'duration=2s' -Replacement 'duration=3s'
Invoke-Case -Name 'arms run for different durations in one block are refused' -Dir $d -Expect 1 -Match 'durations'

# --- the round must be the size and set it claims ----------------------------------------------
$d = Copy-Round -From $base -Name 'truncated'
$all = @(Import-Csv (Join-Path $d 'rows.csv') | Where-Object { -not ($_.Arm -eq 'actix' -and $_.Connections -eq '8' -and $_.Rep -eq '5') })
$all | Export-Csv -Path (Join-Path $d 'rows.csv') -NoTypeInformation -Encoding UTF8
Remove-Item (Join-Path $d 'actix_c8-r1000_5_*.txt')
Invoke-Case -Name 'a short block is refused, not averaged' -Dir $d -Expect 1 -Match 'expected exactly 5'

$d = Copy-Round -From $base -Name 'no-binaries'
Remove-Item (Join-Path $d 'binaries.txt')
Invoke-Case -Name 'a round without binaries.txt is refused' -Dir $d -Expect 1 -Match 'binaries.txt is missing'

# --- a ladder is not a fixed round --------------------------------------------------------------
# Ceiling mode legitimately puts one row per rep per rung into one connection block, so a block is
# larger than -Reps and carries more than one offered rate. The checker certifies fixed rounds only;
# a ladder-shaped directory must be refused by the same bars, not quietly summarised.
$r1 = Join-Path $WorkDir 'ceiling-rung-a'
New-SyntheticRound -Dir $r1
$r2 = Join-Path $WorkDir 'ceiling-rung-b'
New-SyntheticRound -Dir $r2 -Rate 2000
$ceiling = Join-Path $WorkDir 'ceiling-block'
New-Item -ItemType Directory -Path $ceiling | Out-Null
@(Import-Csv (Join-Path $r1 'rows.csv')) + @(Import-Csv (Join-Path $r2 'rows.csv')) |
    Export-Csv -Path (Join-Path $ceiling 'rows.csv') -NoTypeInformation -Encoding UTF8
foreach ($x in @($r1, $r2)) {
    Copy-Item (Join-Path $x '*_load.txt') $ceiling
    Copy-Item (Join-Path $x '*_banner.txt') $ceiling
    Copy-Item (Join-Path $x '*_stderr.txt') $ceiling
    Copy-Item (Join-Path $x '*_counters.txt') $ceiling
}
Copy-Item (Join-Path $r1 'binaries.txt') $ceiling
Invoke-Case -Name 'a ceiling-shaped block is refused as a fixed round' -Dir $ceiling -Expect 1 `
    -Match 'expected exactly 5'

$d = Copy-Round -From $base -Name 'self-hash-differs'
$lines = @(Get-Content (Join-Path $d 'binaries.txt') | ForEach-Object {
        if ($_ -match '^aether_self\|') { $_ -replace ('^aether_self\|[0-9a-f]{64}'), ('aether_self|' + ('f' * 64)) } else { $_ }
    })
Set-Content -Path (Join-Path $d 'binaries.txt') -Value $lines -Encoding Ascii
Invoke-Case -Name 'an aether_self hash that differs from aether is refused' -Dir $d -Expect 1 -Match 'different binary from aether'

# --- what a certified round without a zero may and may not say ---------------------------------
$uncal = Join-Path $WorkDir 'uncalibrated'
New-SyntheticRound -Dir $uncal -Arms @('aether', 'actix', 'axum', 'null')
Invoke-Case -Name 'a round with no self arm is accepted but says it is uncalibrated' -Dir $uncal `
    -Arms @('aether', 'actix', 'axum', 'null') -Expect 0 -Match 'UNCALIBRATED'

$one = Join-Path $WorkDir 'single-shape'
New-SyntheticRound -Dir $one -Conns @(8) -SlowArm 'actix' -SlowFactor 2
Invoke-Case -Name 'one shape cannot produce a candidate, however large its delta' -Dir $one `
    -Expect 0 -Match 'clears the band in one shape' -NotMatch 'CANDIDATE'

# --- the header cells: identity, the instrument, and the factorial ------------------------------
# The cell round's ten labels, in the canonical order the driver uses. Each case below names the
# same list, because the checker refuses rows from an arm the round did not request.
$cellArms = @('aether', 'aether_self', 'aether_flat', 'aether_base', 'aether_nid', 'aether_nct',
    'aether_norm', 'actix', 'axum', 'null')
$cells = Join-Path $WorkDir 'cells'
New-SyntheticRound -Dir $cells -Arms $cellArms
# The four effects the fixture was built to produce, asserted by value. A factorial that added where
# it should subtract, or that mixed up the cells, prints different numbers: with a base p50 median of
# 253 us the declared offsets are id -20, charset -10, bundle -35 and interaction -5.
Invoke-Case -Name 'a cell round is accepted and prints the four declared effects' -Dir $cells -Arms $cellArms -Expect 0 `
    -Match @(
        'id\s+nid - base\s+c8=-20\.0us \(-7\.9%\)\s+c64=-20\.0us',
        'charset\s+nct - base\s+c8=-10\.0us',
        'bundle\s+norm - base\s+c8=-35\.0us',
        'interaction\s+norm - nid - nct \+ base\s+c8=-5\.0us'
    )
# The same run also has to print the cells' own medians, the instrument, and the two controls. The
# shipped arm's alloc cell is n/a (no instrument) while its ctx cell carries a number, which is the
# difference between "this arm allocated nothing" and "this arm was not asked".
Invoke-Case -Name 'cell medians, the allocator column and the controls are all printed' -Dir $cells -Arms $cellArms -Expect 0 `
    -Match @(
        'aether_norm\s+8\s+5\s+1000\.0\s+218\.0',
        'aether_nid\s+8\s+5\s+1000\.0\s+233\.0',
        'aether\s+8\s+5\s+1000\.0\s+253\.0\s+563\.0\s+150\.0\s+6\.5\s+n/a\s+0\.500',
        'aether_base=62\.00',
        'aether_flat=counter off',
        'aether=no instrument',
        'rebuild flat-aether',
        'counter base-flat'
    )

# The 2x2 is one build under four labels. A second hash inside it would make a cell effect a build
# difference wearing a header label, and a counter-off control that shares the counted hash was
# never compiled out, so it controls nothing.
$d = Copy-Round -From $cells -Name 'cell-hash-split'
$lines = @(Get-Content (Join-Path $d 'binaries.txt') | ForEach-Object {
        if ($_ -match '^aether_nid\|') { $_ -replace ('^aether_nid\|[0-9a-f]{64}'), ('aether_nid|' + ('7' * 64)) } else { $_ }
    })
Set-Content -Path (Join-Path $d 'binaries.txt') -Value $lines -Encoding Ascii
Invoke-Case -Name 'a cell arm built as a second binary is refused' -Dir $d -Arms $cellArms -Expect 1 `
    -Match 'one build measured four times'

$d = Copy-Round -From $cells -Name 'flat-hash-same'
$lines = @(Get-Content (Join-Path $d 'binaries.txt') | ForEach-Object {
        if ($_ -match '^aether_flat\|') { $_ -replace ('^aether_flat\|[0-9a-f]{64}'), ('aether_flat|' + ('2' * 64)) } else { $_ }
    })
Set-Content -Path (Join-Path $d 'binaries.txt') -Value $lines -Encoding Ascii
Invoke-Case -Name 'a counter-off control built as the counted binary is refused' -Dir $d -Arms $cellArms -Expect 1 `
    -Match 'was not compiled out'

$zeroCells = Join-Path $WorkDir 'cells-zero'
New-SyntheticRound -Dir $zeroCells -Arms $cellArms -CellOffsets @{ base = 0; nid = 0; nct = 0; norm = 0 }
Invoke-Case -Name 'an effect of zero prints as not resolved, never as a difference' -Dir $zeroCells -Arms $cellArms -Expect 0 `
    -Match @('bundle\s+norm - base\s+c8=\+0\.0us(?s).*?c8=not resolved')

# The interaction is a sum of four medians where every other contrast is a difference of two, so its
# yardstick is sqrt(2) times the band. Here aether_self is 10% slower, which puts the p50 band at
# 25 us, and the declared offsets give an interaction of +30 us with nid/charset/bundle all inside
# that band. Against the band alone this printed "resolved" out of arithmetic no input supports -
# which is what the 2026-11-14 pilot did on the real arms.
$faint = Join-Path $WorkDir 'cells-band-half'
New-SyntheticRound -Dir $faint -Arms $cellArms -SlowArm 'aether_self' -SlowFactor 1.1 `
    -CellOffsets @{ base = 0; nid = -20; nct = -10; norm = 0 }
Invoke-Case -Name 'an interaction inside sqrt(2) bands prints as not resolved' -Dir $faint -Arms $cellArms -Expect 0 `
    -Match @('p50:(?s).*?interaction\s+norm - nid - nct \+ base[^\n]*c8=\+30\.0us \(\+11\.9%\)',
        'p50:(?s).*?interaction\s+norm - nid - nct \+ base[^\n]*\n\s+c8=not resolved\s+c64=not resolved') `
    -NotMatch 'p50:(?s).*?interaction[^\n]*\n\s+c8=resolved'

# The same yardstick has to keep calling a larger four-term contrast a finding, or it is just a
# silencer: an interaction of -45 us clears sqrt(2) times the same 25 us band.
$strong = Join-Path $WorkDir 'cells-band-clear'
New-SyntheticRound -Dir $strong -Arms $cellArms -SlowArm 'aether_self' -SlowFactor 1.1 `
    -CellOffsets @{ base = 0; nid = 20; nct = 20; norm = -5 }
Invoke-Case -Name 'an interaction larger than sqrt(2) bands still resolves' -Dir $strong -Arms $cellArms -Expect 0 `
    -Match @('p50:(?s).*?interaction\s+norm - nid - nct \+ base[^\n]*c8=-45\.0us',
        'p50:(?s).*?interaction\s+norm - nid - nct \+ base[^\n]*\n\s+c8=resolved\s+c64=resolved')

# The band is a proxy for noise built from two medians, and with five reps it can collapse. The
# rehearsal of 2026-11-14 measured aether 800 us against aether_self 802 us - a 2 us band - and the
# checker called a +101 us effect from *removing* a request-id header "resolved", while the base
# arm's own reps ranged over 394 us. The reps' scatter is the floor: the same +100 us effect here
# sits well inside a 204 us range and must read "not resolved".
$scattered = Join-Path $WorkDir 'cells-scatter'
New-SyntheticRound -Dir $scattered -Arms $cellArms -RepJitter 50 `
    -CellOffsets @{ base = 0; nid = 100; nct = 0; norm = 0 }
Invoke-Case -Name 'an effect inside the reps own scatter is not resolved' -Dir $scattered -Arms $cellArms -Expect 0 `
    -Match @('id\s+nid - base\s+c8=\+100\.0us \(',
        'id\s+nid - base[^\n]*\n\s+c8=not resolved\s+c64=not resolved') `
    -NotMatch 'id\s+nid - base[^\n]*\n\s+c8=resolved'

# And the floor must not silence a real one: the same scatter, an effect of +400 us, still clears it.
$clearScatter = Join-Path $WorkDir 'cells-scatter-clear'
New-SyntheticRound -Dir $clearScatter -Arms $cellArms -RepJitter 50 `
    -CellOffsets @{ base = 0; nid = 400; nct = 0; norm = 0 }
Invoke-Case -Name 'an effect larger than the reps own scatter still resolves' -Dir $clearScatter -Arms $cellArms -Expect 0 `
    -Match @('id\s+nid - base[^\n]*\n\s+c8=resolved\s+c64=resolved')

$d = Copy-Round -From $cells -Name 'cell-row-variant'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether_nid' -and $r.Connections -eq '8' -and $r.Rep -eq '1' } `
    -Values @{ Variant = 'nct' }
Invoke-Case -Name 'a cell row whose Variant is not the cell its label names is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'the label and the row disagree'

$d = Copy-Round -From $cells -Name 'cell-banner-variant'
Set-Content -Path (Join-Path $d 'aether_norm_c8-r1000_2_banner.txt') -Value @(
    'Variant: nct',
    'http://0.0.0.0:3311',
    'Workers     : 8 (AETHER_WORKERS unset, defaulted)'
) -Encoding Ascii
Invoke-Case -Name 'a banner reporting another cell than the label promises is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'is not the cell it is filed under'

$d = Copy-Round -From $cells -Name 'cell-banner-silent'
Set-Content -Path (Join-Path $d 'aether_base_c64-r1000_4_banner.txt') -Value @(
    'http://0.0.0.0:3311',
    'Workers     : 8 (AETHER_WORKERS unset, defaulted)'
) -Encoding Ascii
Invoke-Case -Name 'a cell banner with no Variant line is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'never stated the cell it served'

$d = Copy-Round -From $cells -Name 'noncell-row-variant'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'axum' -and $r.Connections -eq '8' -and $r.Rep -eq '2' } `
    -Values @{ Variant = 'norm' }
Invoke-Case -Name 'a row claiming a cell under an arm that has none is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'has no header cell'

$d = Copy-Round -From $cells -Name 'no-variant-column'
$all = @(Import-Csv (Join-Path $d 'rows.csv') | Select-Object * -ExcludeProperty Variant)
$all | Export-Csv -Path (Join-Path $d 'rows.csv') -NoTypeInformation -Encoding UTF8
Invoke-Case -Name 'a cell round whose rows carry no Variant column is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'no Variant column'

# --- the allocator's record has to be the one the row quotes -----------------------------------
$d = Copy-Round -From $cells -Name 'alloc-missing'
Remove-Item (Join-Path $d 'aether_base_c8-r1000_1_alloc.txt')
Invoke-Case -Name 'a counted arm without its allocator record is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'allocator record'

$d = Copy-Round -From $cells -Name 'alloc-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether_nct' -and $r.Connections -eq '64' -and $r.Rep -eq '3' } `
    -Values @{ Allocs = '123999' }
Invoke-Case -Name 'a count its own allocator record does not give is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'its own instrument disagree'

$d = Copy-Round -From $cells -Name 'alloc-ratio-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether_norm' -and $r.Connections -eq '8' -and $r.Rep -eq '2' } `
    -Values @{ AllocsPerReq = '31.5' }
Invoke-Case -Name 'a ratio its own allocator record does not give is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'the ratio and its own instrument disagree'

$d = Copy-Round -From $cells -Name 'alloc-other-rep'
Set-Evidence -Path (Join-Path $d 'aether_nid_c8-r1000_4_alloc.txt') `
    -Pattern 'completed=2000' -Replacement 'completed=1999'
Invoke-Case -Name "an allocator record naming another rep's completed count is refused" -Dir $d -Arms $cellArms `
    -Expect 1 -Match "the record is another rep's"

$d = Copy-Round -From $cells -Name 'alloc-in-control'
Set-Content -Path (Join-Path $d 'aether_flat_c8-r1000_1_alloc.txt') -Value @(
    'allocs_before=1',
    'allocs_after=2',
    'completed=2000'
) -Encoding Ascii
Invoke-Case -Name 'the counter-off control owning an allocator record is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'counter-off control owns an allocator record'

$d = Copy-Round -From $cells -Name 'alloc-on-shipped'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'aether' -and $r.Connections -eq '8' -and $r.Rep -eq '1' } `
    -Values @{ Allocs = '10' }
Invoke-Case -Name 'an allocation count on an arm without an instrument is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'the counter is in the wrong build'

$d = Copy-Round -From $cells -Name 'alloc-unreadable'
Set-Content -Path (Join-Path $d 'aether_base_c64-r1000_5_alloc.txt') -Value 'counter lost' -Encoding Ascii
Invoke-Case -Name 'an allocator record with no readings in it is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'Allocs has no source'

# --- context switches are re-derived like cpu/req, and reported as an indicator -----------------
$d = Copy-Round -From $cells -Name 'ctx-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'actix' -and $r.Connections -eq '8' -and $r.Rep -eq '3' } `
    -Values @{ CtxSwitch = '1500' }
Invoke-Case -Name 'a context-switch count its own record does not carry is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'context switches, its own counters give'

$d = Copy-Round -From $cells -Name 'ctx-ratio-tamper'
Set-Rows -Dir $d -Where { param($r) $r.Arm -eq 'axum' -and $r.Connections -eq '64' -and $r.Rep -eq '2' } `
    -Values @{ CtxSwitchPerReq = '9.5' }
Invoke-Case -Name 'a context-switch ratio its own record does not give is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'the ratio and its own record disagree'

$d = Copy-Round -From $cells -Name 'ctx-unsourced'
Set-Evidence -Path (Join-Path $d 'axum_c8-r1000_2_counters.txt') `
    -Pattern 'ctx_switches=[^\r\n]*\r?\n' -Replacement ''
Invoke-Case -Name 'a context-switch count with no record line is refused' -Dir $d -Arms $cellArms `
    -Expect 1 -Match 'the column has no source'

# --- verdict ----------------------------------------------------------------------------------
$failed = @($results | Where-Object { -not $_.Ok })
Write-Host ''
Write-Host ("{0} case(s): {1} passed, {2} failed" -f $results.Count, ($results.Count - $failed.Count), $failed.Count)
if ($failed.Count -gt 0) {
    Write-Host 'The checker and its declared rules disagree; fix one, not this list.' -ForegroundColor Red
    exit 1
}
Write-Host 'Every declared rule still bites.' -ForegroundColor Gray
exit 0
