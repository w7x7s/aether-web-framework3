#Requires -Version 5.1
<#
.SYNOPSIS
    The owner-run comparison ladder: Aether vs Actix Web vs Axum, with a null arm as the harness
    floor.

.DESCRIPTION
    This script is measurement infrastructure, not a result. It starts each arm as its own process,
    proves the arm is the process answering the port, offers the same fixed rate to every arm with
    the repository's open-loop generator, reads that process' own CPU seconds and peak working set
    around the run, and stops it. The numbers it prints were measured on this box in this session;
    they are not published results, and the owner re-runs them per the 2026-10-24 ruling.

    Two modes:

      * Fixed (default): every arm is offered the SAME rate for the same duration over the same
        connection count. This is the fair comparison — the same work with the same offered load —
        so the rows answer "at equal load, what latency, CPU per request and memory does each
        framework cost?" The achieved rate is then an identity check (all arms should deliver the
        offered rate), not a throughput ranking.

      * Ceiling (-Ceiling): a doubling ladder from -CeilingStart. A rung is "delivered" by an arm
        only when every rep at it exits 0; that arm drops out there while the others keep climbing,
        because stopping the whole ladder at the first miss would let the blocking null arm cap
        every framework's reading. The last delivered rate is named "highest delivered offered
        rate", never "the server's ceiling": the generator runs on the same box, and on Windows
        the generator's 1 ms timer floor caps the offered rate at 500/s per connection (4 000/s
        over 8 connections), which the script reports as generator-capped rather than as a server
        property.

    The null arm is a blocking thread-per-connection server with a fixed response. It is the floor
    the generator and the operating system impose with no framework in the path, not a competitor;
    its memory figure is dominated by thread stacks.

    Header decision (owner, 2026-11-05, option (a) — measure as it is): Aether emits
    `Content-Type: application/json; charset=utf-8` and an `X-Request-ID` header; Actix and Axum
    emit `Content-Type: application/json` and no request id. The certified arms are left exactly as
    each framework ships them, so the measured difference includes those headers. The header cells
    below are a separate, explicitly requested experiment: they are the same framework answering
    through one of four declared response shapes, never a silent edit to the shipped arm.

    Header cells (`aether_base`, `aether_nid`, `aether_nct`, `aether_norm`): one binary built from
    `aether_norm_arm`, selected per rep by `AETHER_ARM_CELL`. `nid` drops only the `X-Request-ID`
    emission, `nct` only the `; charset=utf-8` suffix, `norm` both. The arm prints `Variant:<cell>`
    before the framework banner and the harness refuses a label and a banner that disagree. The
    same source is built twice: `aether_norm` carries a `#[global_allocator]` counter and answers
    `GET /__alloc`, `aether_flat` is the control with the counter compiled out. That is what
    separates the counter's own cost (`aether_base - aether_flat`) from a header effect.

.PARAMETER Arms
    Comma-separated subset of
    `aether,aether_self,aether_flat,aether_base,aether_nid,aether_nct,aether_norm,actix,axum,null`,
    in run order. Deliberately a string, not an array: `powershell -File` passes `aether,actix` as
    one argv token and an array parameter reads it through the locale's list separator. The script
    splits and validates instead. Naming `aether_self` here is the same request as `-SelfArm`; the
    checker's canonical list names it, so that list can be passed through unchanged.

.PARAMETER Connections
    Comma-separated connection counts, e.g. `8,64`. On Windows `rate / connections` must stay at or
    below 500/s, so the offered rate bounds the connection count and vice versa.

.PARAMETER Rate
    The fixed offered rate for the default mode, in requests per second.

.PARAMETER Ceiling
    Run the doubling ladder instead of the fixed-rate matrix. Each rung runs -Reps reps.

.PARAMETER SelfArm
    Measure the Aether binary a second time under the `aether_self` label, in the same session.
    That delta is this harness's own zero; a framework delta smaller than it is not an effect.
    Without this switch the script says so at the end rather than letting the table be read as
    calibrated.

.PARAMETER ArmWorkers
    AETHER_WORKERS for every arm. 0 means inherit: each runtime's own default is measured and the
    arm's banner reports what that actually was, rather than the script guessing num_cpus.

.PARAMETER OutDir
    Where the per-arm banners, stderr, generator output and rows.csv are written. Defaults under
    framework/target so it is already outside the tracked tree.

.PARAMETER NoBuild
    Skip the two cargo builds. Use only when both binaries were built from the exact tree under
    measurement; a stale arm is a row that describes a different program.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1
    # the fair matrix: 3 000/s x 8s over 8 and 64 connections, all four arms, 3 reps, rotated

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 -Arms aether,actix -Rate 2000 -Connections 8,64 -Reps 3 -SelfArm
    # the owner's step 1 alone, with the harness's own zero: Aether against Actix and Aether
    # measured a second time, same offered load, both connection shapes

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 -Ceiling -CeilingStart 2000 -ArmWorkers 0
    # the highest offered rate each arm delivers, doubling until that arm misses a rung

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\compare_arms.ps1 `
        -Arms aether,aether_self,aether_flat,aether_base,aether_nid,aether_nct,aether_norm,actix,axum,null `
        -Reps 5 -OutDir framework\target\compare-arms-headers
    # the declared header-cell round: ten labels, both shapes, with the counter's own cost and the
    # rebuild separated by the two controls; the checker prints the factorial and its band

.NOTES
    On a host whose execution policy makes script files Restricted, the bare invocation is refused
    before a single argument is read. Every example above therefore carries
    `-NoProfile -ExecutionPolicy Bypass -File`, which scopes the exception to one process.
#>
[CmdletBinding()]
param(
    [string]$Arms = 'aether,actix,axum,null',
    [string]$Connections = '8,64',
    [double]$Rate = 3000,
    [int]$Duration = 8,
    [int]$Reps = 3,
    [int]$ArmWorkers = 0,
    [int]$Port = 3311,
    [switch]$Ceiling,
    [switch]$SelfArm,
    [double]$CeilingStart = 2000,
    [double]$CeilingMax = 32000,
    [double]$CeilingFactor = 2,
    [string]$OutDir = '',
    [switch]$NoBuild
)

$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'load_arm.ps1')

$FrameworkDir = Split-Path -Parent $PSScriptRoot
$ComparatorDir = Join-Path $FrameworkDir 'benchmarks\comparators'
$Loadgen = Join-Path $FrameworkDir 'target\release\examples\openloop_loadgen.exe'
if (-not $OutDir) { $OutDir = Join-Path $FrameworkDir 'target\compare-arms' }

# Same reason as workers_sweep.ps1: split before any numeric conversion, so a `-File` token that
# still contains a comma cannot be read through the locale's group separator.
$connectionList = @()
foreach ($token in ($Connections -split '[,\s]+' | Where-Object { $_ -ne '' })) {
    $value = 0
    if (-not [int]::TryParse($token, [ref]$value) -or $value -le 0) {
        Write-Host ("-Connections item '{0}' is not a positive integer" -f $token) -ForegroundColor Red
        Write-Host '  Use comma-separated integers, e.g. 8,64.'
        exit 2
    }
    # The shape is part of the evidence filename, so a repeated shape would run its rep numbers twice
    # into the same files and leave rows that describe neither run.
    if ($connectionList -contains $value) {
        Write-Host ("-Connections repeats {0}; list each connection count once" -f $value) -ForegroundColor Red
        exit 2
    }
    $connectionList += $value
}
if ($connectionList.Count -eq 0) { Write-Host '-Connections was empty.' -ForegroundColor Red; exit 2 }

$allArms = @('aether', 'aether_self', 'aether_flat', 'aether_base', 'aether_nid', 'aether_nct',
    'aether_norm', 'actix', 'axum', 'null')
$wanted = @($Arms -split '[,\s]+' | Where-Object { $_ -ne '' })
$seenArm = @{}
foreach ($name in $wanted) {
    if ($allArms -notcontains $name) {
        Write-Host ("-Arms item '{0}' is not one of {1}" -f $name, ($allArms -join ', ')) -ForegroundColor Red
        exit 2
    }
    # The arm label is also the evidence filename, so a repeat would overwrite one arm's rows.
    if ($seenArm.ContainsKey($name)) {
        Write-Host ("-Arms repeats '{0}'; list each arm once" -f $name) -ForegroundColor Red
        exit 2
    }
    $seenArm[$name] = $true
}
if ($wanted.Count -eq 0) { Write-Host '-Arms was empty.' -ForegroundColor Red; exit 2 }

# The harness's own zero: the SAME Aether binary measured twice, under a different label, in the
# same session. Whatever delta prints between these two arms is measurement, not a framework
# effect, so no Aether-vs-Actix delta may be announced until it is larger than that.
# Naming aether_self in -Arms is the same request as -SelfArm (the checker's canonical list names
# it, so a copy of that list must not be refused), and asking both ways is one request, not two rows.
$wantSelf = ($wanted -contains 'aether_self') -or $SelfArm
$wanted = @($wanted | Where-Object { $_ -ne 'aether_self' })
if ($wantSelf) {
    if ($wanted -notcontains 'aether') {
        Write-Host 'the aether_self arm needs aether in -Arms; the null arm here is the no-framework floor, not this harness''s zero' -ForegroundColor Red
        exit 2
    }
    $withSelf = @()
    foreach ($name in $wanted) {
        $withSelf += $name
        if ($name -eq 'aether') { $withSelf += 'aether_self' }
    }
    $wanted = $withSelf
}

$exeFor = @{
    aether = Join-Path $ComparatorDir 'target\release\aether_arm.exe'
    actix  = Join-Path $ComparatorDir 'target\release\actix_arm.exe'
    axum   = Join-Path $ComparatorDir 'target\release\axum_arm.exe'
    null   = Join-Path $ComparatorDir 'target\release\null_arm.exe'
}
# The self arm is the identical Aether binary under a second label, not a fifth program.
$exeFor['aether_self'] = $exeFor['aether']

# The cell arms are two programs from one source. `aether_norm` is the counted build and serves all
# four cells by AETHER_ARM_CELL; `aether_flat` is the same source with the counter compiled out, so
# `aether_base - aether_flat` is the counter's own cost and not an argument about it.
$cellFor = @{
    aether_base = 'base'
    aether_nid  = 'nid'
    aether_nct  = 'nct'
    aether_norm = 'norm'
    aether_flat = 'base'
}
$countedExe = Join-Path $ComparatorDir 'target\release\aether_norm.exe'
$flatExe = Join-Path $ComparatorDir 'target\release\aether_flat.exe'
foreach ($name in @('aether_base', 'aether_nid', 'aether_nct', 'aether_norm')) { $exeFor[$name] = $countedExe }
$exeFor['aether_flat'] = $flatExe
# Only the counted build answers /__alloc; the control must not carry the instrument, which is why
# the harness refuses a counted build that cannot answer and the checker refuses a counter in the
# control build.
$expectAllocsFor = @{ aether_base = $true; aether_nid = $true; aether_nct = $true; aether_norm = $true }
$needsCell = @($wanted | Where-Object { $cellFor.ContainsKey($_) }).Count -gt 0

New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
# A directory that already holds rows.csv already describes a run. A new round started in it would
# leave that file untouched until its first rep, so a build failure, a refused argument or an
# interruption before rep 1 would leave the earlier run sitting there - and the checker would accept
# a round that just did not happen. Refusing is also what the README means by a re-run being its own
# directory: the two are never merged.
if (Test-Path (Join-Path $OutDir 'rows.csv')) {
    Write-Host ("{0} already holds rows.csv from an earlier run" -f $OutDir) -ForegroundColor Red
    Write-Host '  use a fresh -OutDir: a run directory describes exactly one round, and a re-run'
    Write-Host '  is a separately labelled directory with its own checker call'
    exit 2
}

if (-not $NoBuild) {
    Write-Host 'building the comparator arms and the load generator ...'
    Push-Location $ComparatorDir
    try { & cargo build --release } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw "comparator build failed (exit $LASTEXITCODE)" }
    if ($needsCell) {
        # Two programs from one source. The counted build is copied out first, because the
        # counter-off build writes the same target path; copying afterwards would leave both labels
        # pointing at the control and silently measure one build twice.
        Write-Host 'building the header-cell arm (counted) and its counter-off control ...'
        Push-Location $ComparatorDir
        try {
            & cargo build --release -p aether_norm_arm --features alloc_count
            if ($LASTEXITCODE -eq 0) {
                Copy-Item (Join-Path $ComparatorDir 'target\release\aether_norm_arm.exe') $countedExe -Force
                & cargo build --release -p aether_norm_arm --no-default-features
            }
            if ($LASTEXITCODE -eq 0) {
                Copy-Item (Join-Path $ComparatorDir 'target\release\aether_norm_arm.exe') $flatExe -Force
            }
        } finally { Pop-Location }
        if ($LASTEXITCODE -ne 0) { throw "header-cell arm build failed (exit $LASTEXITCODE)" }
    }
    Push-Location $FrameworkDir
    try { & cargo build --release -p aether-tests --example openloop_loadgen } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw "load generator build failed (exit $LASTEXITCODE)" }
}

foreach ($name in $wanted) {
    if (-not (Test-Path $exeFor[$name])) {
        Write-Host ("{0} arm is missing: {1}" -f $name, $exeFor[$name]) -ForegroundColor Red
        Write-Host '  re-run without -NoBuild'
        exit 2
    }
}
if (-not (Test-Path $Loadgen)) {
    Write-Host ("load generator is missing: {0}" -f $Loadgen) -ForegroundColor Red
    Write-Host '  re-run without -NoBuild'
    exit 2
}
# -Rate belongs to fixed mode. In ceiling mode the rungs are validated one at a time, so validating
# the unused -Rate here would refuse a legal ladder for a rate it never offers.
# Every requested shape is validated, not just the first: checking only the first made the outcome
# depend on argument order (-Connections 8,64 was refused while 64,8 silently ran the legal half).
# A requested shape the generator cannot offer refuses the command, because a rows.csv short of a
# shape it was asked for cannot show that it is short.
if (-not $Ceiling) {
    foreach ($conn in $connectionList) {
        if (-not (Test-LoadShape -Rate $Rate -Connections $conn)) { exit 2 }
    }
}

# The banner proves which port answered and how many workers it had; it does not prove which build
# produced these rows. Written after the build (so it describes the binaries about to run) and
# before the first arm, one line per program that will be measured. check_arms_run.ps1 refuses a
# round without it, because otherwise a certified row names an arm and not a build.
$binaryLines = @()
foreach ($name in ($wanted | Sort-Object -Unique)) {
    $exe = $exeFor[$name]
    $exeInfo = Get-Item $exe
    $hash = (Get-FileHash -Algorithm SHA256 -Path $exe).Hash.ToLowerInvariant()
    $binaryLines += ("{0}|{1}|{2}|{3}|{4}" -f $name, $hash, $exeInfo.Length,
        $exeInfo.LastWriteTimeUtc.ToString('yyyy-MM-ddTHH:mm:ssZ'), $exe)
}
$genInfo = Get-Item $Loadgen
$genHash = (Get-FileHash -Algorithm SHA256 -Path $Loadgen).Hash.ToLowerInvariant()
$binaryLines += ("loadgen|{0}|{1}|{2}|{3}" -f $genHash, $genInfo.Length,
    $genInfo.LastWriteTimeUtc.ToString('yyyy-MM-ddTHH:mm:ssZ'), $Loadgen)
Set-Content -Path (Join-Path $OutDir 'binaries.txt') -Value $binaryLines -Encoding UTF8

$ExpectFile = Join-Path $OutDir 'expect_health.json'
# Byte-for-byte, no BOM and no trailing newline: the generator compares the body exactly, and a
# PowerShell UTF8 writer would prepend three bytes that turn every arm into a mismatch.
$noBom = New-Object System.Text.UTF8Encoding($false)
[IO.File]::WriteAllText($ExpectFile, '{"status":"healthy"}', $noBom)

Write-Host ("compare-arms: arms={0}" -f ($wanted -join ', '))
Write-Host ("              connections={0}, port {1}, workers {2}, reps {3}" -f
    ($connectionList -join ', '), $Port,
    $(if ($ArmWorkers -gt 0) { $ArmWorkers } else { 'inherit' }), $Reps)
if ($Ceiling) {
    Write-Host ("              ceiling ladder {0}/s x{1} up to {2}/s, {3}s per rep" -f
        $CeilingStart, $CeilingFactor, $CeilingMax, $Duration)
} else {
    Write-Host ("              fixed load {0}/s x {1}s" -f $Rate, $Duration)
}

function Invoke-Arm {
    param([string]$Name, [int]$Conn, [double]$OfferedRate, [int]$Rep)
    $cell = ''
    if ($cellFor.ContainsKey($Name)) { $cell = $cellFor[$Name] }
    return Invoke-LoadArm -Name $Name -Exe $exeFor[$Name] -Loadgen $Loadgen -Port $Port `
        -Path '/health' -ExpectFile $ExpectFile -OutDir $OutDir -Rate $OfferedRate `
        -Duration $Duration -Connections $Conn -ArmWorkers $ArmWorkers -Rep $Rep `
        -ArmCell $cell -ExpectAllocs:($expectAllocsFor.ContainsKey($Name)) `
        -FileTag ("c{0}-r{1}" -f $Conn, $OfferedRate)
}

$rows = @()
function Save-Rows {
    # Rewritten after every rep rather than once at the end: a round interrupted at rep 45 keeps the
    # rows it did measure. A partial file is still refused by check_arms_run.ps1, which requires
    # exactly Reps rows per block, so this preserves evidence without weakening acceptance.
    $rows | Export-Csv -Path (Join-Path $OutDir 'rows.csv') -NoTypeInformation
}

if (-not $Ceiling) {
    foreach ($conn in $connectionList) {
        for ($rep = 1; $rep -le $Reps; $rep++) {
            # Rotate which arm runs first so a warming box or a background task cannot land on the
            # same arm every rep and be read as that framework's cost.
            $order = @($wanted)
            $offset = ($rep - 1) % $wanted.Count
            if ($offset -gt 0) { $order = @($order[$offset..($order.Count - 1)]) + @($order[0..($offset - 1)]) }
            Write-Host ("  conns={0} rep {1} order: {2}" -f $conn, $rep, ($order -join ', '))
            foreach ($name in $order) {
                $row = Invoke-Arm -Name $name -Conn $conn -OfferedRate $Rate -Rep $rep
                $row | Add-Member -NotePropertyName Connections -NotePropertyValue $conn
                $row | Add-Member -NotePropertyName OfferedRate -NotePropertyValue $Rate
                $rows += $row
                Save-Rows
                Start-Sleep -Milliseconds 500
            }
        }
    }
} else {
    foreach ($conn in $connectionList) {
        $rung = $CeilingStart
        $cappedByGenerator = $false
        # Each arm has its own highest delivered rate; an arm that misses a rung drops out of the
        # ladder there while the others keep climbing. Stopping the whole ladder at the first arm
        # that misses would let the blocking null arm cap every framework's reading.
        $alive = @($wanted)
        while ($rung -le $CeilingMax -and $alive.Count -gt 0) {
            if (-not (Test-LoadShape -Rate $rung -Connections $conn)) { $cappedByGenerator = $true; break }
            $rungRows = @()
            for ($rep = 1; $rep -le $Reps; $rep++) {
                $order = @($wanted | Where-Object { $alive -contains $_ })
                $offset = ($rep - 1) % $order.Count
                if ($offset -gt 0) { $order = @($order[$offset..($order.Count - 1)]) + @($order[0..($offset - 1)]) }
                foreach ($name in $order) {
                    $row = Invoke-Arm -Name $name -Conn $conn -OfferedRate $rung -Rep $rep
                    $row | Add-Member -NotePropertyName Connections -NotePropertyValue $conn
                    $row | Add-Member -NotePropertyName OfferedRate -NotePropertyValue $rung
                    $rows += $row
                    Save-Rows
                    $rungRows += $row
                    Start-Sleep -Milliseconds 500
                }
            }
            # A rung is delivered by an arm only when EVERY rep at it exited 0 and delivered the
            # rate; one missed rep is that arm's first undelivered rung.
            $delivered = @($rungRows | Where-Object { $_.Usable } | ForEach-Object { $_.Arm } | Select-Object -Unique)
            $alive = @($alive | Where-Object { $delivered -contains $_ })
            $rung = $rung * $CeilingFactor
        }
        if ($cappedByGenerator) {
            Write-Host ("  conns={0}: generator-capped - the next rung would exceed 500/s per connection on Windows" -f $conn) -ForegroundColor Yellow
        }
        foreach ($name in $wanted) {
            $deliveredRows = @($rows | Where-Object { $_.Arm -eq $name -and $_.Connections -eq $conn -and $_.Usable })
            if ($deliveredRows.Count -eq 0) {
                Write-Host ("  conns={0} {1,-11}: no rate delivered" -f $conn, $name) -ForegroundColor Red
                continue
            }
            $top = ($deliveredRows | Measure-Object -Property OfferedRate -Maximum).Maximum
            Write-Host ("  conns={0} {1,-11}: highest delivered offered rate {2}/s" -f $conn, $name, $top)
        }
    }
}

$rows | Export-Csv -Path (Join-Path $OutDir 'rows.csv') -NoTypeInformation
if ($rows.Count -eq 0) {
    Write-Host 'no rows were measured - nothing above can be read' -ForegroundColor Red
    exit 2
}
# Every row must still own its own generator output. A row whose evidence was overwritten is a
# number nobody can defend, so this fails the run instead of leaving it to be noticed later.
$missingEvidence = @()
foreach ($r in $rows) {
    $tag = "c{0}-r{1}" -f $r.Connections, $r.OfferedRate
    $stem = "$($r.Arm)_${tag}_$($r.Rep)"
    if (-not (Test-Path (Join-Path $OutDir "$stem`_load.txt"))) { $missingEvidence += $stem }
}
if ($missingEvidence.Count -gt 0) {
    Write-Host ("evidence file is missing for {0} row(s): {1}" -f
        $missingEvidence.Count, (($missingEvidence | Select-Object -First 6) -join ', ')) -ForegroundColor Red
    Write-Host '  a row without its own output cannot be defended; do not read this run'
    exit 2
}

Write-Host ''
Write-Host 'medians (only reps that exited 0 and delivered the rate are counted):'
Write-Host ("  {0,-12} {1,6} {2,5} {3,5} {4,10} {5,9} {6,9} {7,10} {8,9} {9,9}" -f
    'arm', 'conns', 'reps', 'pass', 'rps', 'p50us', 'p99us', 'cpu_us/req', 'peak_MB', 'alloc/req')

foreach ($conn in $connectionList) {
    foreach ($name in $wanted) {
        $armRows = @($rows | Where-Object { $_.Arm -eq $name -and $_.Connections -eq $conn })
        if ($armRows.Count -eq 0) { continue }
        $good = @($armRows | Where-Object { $_.Usable })
        if ($Ceiling -and $good.Count -gt 0) {
            # Ceiling mode reports the highest rung EVERY rep delivered, not an average across
            # rungs: a rate one rep missed is that arm's first undelivered rung. An arm with usable
            # rows but no such rung has no ceiling to report, so it is named, not averaged.
            $top = $null
            foreach ($r in @($good | ForEach-Object { $_.OfferedRate } | Sort-Object -Unique)) {
                if (@($good | Where-Object { $_.OfferedRate -eq $r }).Count -eq $Reps) { $top = $r }
            }
            if ($null -eq $top) {
                Write-Host ("  {0,-12} {1,6} {2,5} {3,5}  no rung was delivered by every rep ({4} usable row(s))" -f
                    $name, $conn, $Reps, 0, $good.Count) -ForegroundColor Red
                continue
            }
            $good = @($good | Where-Object { $_.OfferedRate -eq $top })
        }
        if ($good.Count -eq 0) {
            $failedSum = 0; $mismatchSum = 0
            foreach ($r in $armRows) { $failedSum += $r.Failed; $mismatchSum += $r.Mismatch }
            Write-Host ("  {0,-12} {1,6} {2,5} {3,5}  no usable rep ({4} rejected; failed={5} mismatch={6})" -f
                $name, $conn, $armRows.Count, 0, ($armRows.Count), $failedSum, $mismatchSum) -ForegroundColor Red
            continue
        }
        $bannerWorkers = ($good | ForEach-Object { $_.BannerWorkers } | Select-Object -First 1)
        # The allocator column is n/a rather than 0.0 for an arm with no instrument: an empty field
        # converted to zero would print "this arm allocated nothing", which is the opposite claim.
        $allocRows = @($good | Where-Object { "$($_.AllocsPerReq)" -ne '' })
        $allocText = if ($allocRows.Count -gt 0) { "{0:0.00}" -f (Get-ArmMedian $allocRows 'AllocsPerReq') } else { 'n/a' }
        # One decimal in every column of both tables: an even number of usable reps has a fractional
        # median, and a second display precision would print another number for the same rows than
        # check_arms_run.ps1 does.
        Write-Host ("  {0,-12} {1,6} {2,5} {3,5} {4,10} {5,9} {6,9} {7,10} {8,9} {9,9}  workers {10}" -f
            $name, $conn, $Reps, $good.Count,
            ("{0:0.0}" -f (Get-ArmMedian $good 'Rps')), ("{0:0.0}" -f (Get-ArmMedian $good 'P50')),
            ("{0:0.0}" -f (Get-ArmMedian $good 'P99')),
            ("{0:0.0}" -f (Get-ArmMedian $good 'UsCpu')), ("{0:0.0}" -f (Get-ArmMedian $good 'PeakRssMb')),
            $allocText, $bannerWorkers)
    }
}

# The deltas are ratios against Aether at the SAME connection count, each taken from that arm's
# median of usable reps. A ratio is printed only when both sides exist; a missing row is reported
# above as a rejected arm, never silently compared against zero. A mean here would print a second,
# differently-defined number for the same quantity the checker reports as a median, and one outlier
# rep would move it: the statistic has to be the one the acceptance rule and the README name. The
# unrounded median is what a ratio divides, so both tools divide the same numbers.
$medianOf = {
    param([string]$Name, [int]$Conn, [string]$Prop)
    $sel = @($rows | Where-Object { $_.Arm -eq $Name -and $_.Connections -eq $Conn -and $_.Usable })
    if ($Ceiling -and $sel.Count -gt 0) {
        $top = ($sel | Measure-Object -Property OfferedRate -Maximum).Maximum
        $sel = @($sel | Where-Object { $_.OfferedRate -eq $top })
    }
    if ($sel.Count -eq 0) { return $null }
    return (Get-Median -Values @($sel | ForEach-Object { $_.$Prop }))
}

# A zero CPU figure is the process CPU clock's resolution, not free work: Windows advances that
# clock in scheduler ticks, so a short or light run reads zero. Say so instead of letting a 0 enter
# a ratio (a missing denominator prints as n/a, which hides why).
$unresolvedCpu = @($rows | Where-Object { $_.Usable -and $_.UsCpu -eq 0 })
if ($unresolvedCpu.Count -gt 0) {
    $names = ($unresolvedCpu | ForEach-Object { "$($_.Arm)@$($_.Connections)conns" } | Select-Object -Unique) -join ', '
    Write-Host ''
    Write-Host ("cpu/req reads 0 in {0} usable row(s) ({1}): that is below the process CPU clock's" -f
        $unresolvedCpu.Count, $names) -ForegroundColor Yellow
    Write-Host 'tick, not zero work. Use a longer -Duration or a higher -Rate before quoting it.' -ForegroundColor Yellow
}

if (-not $Ceiling -and ($wanted -contains 'aether')) {
    Write-Host ''
    Write-Host 'ratios against Aether at the same connection count (1.00 = equal; lower is cheaper for'
    Write-Host 'cpu/req and p99; the null row is the floor, not a competitor):'
    foreach ($conn in $connectionList) {
        $baseRps = & $medianOf 'aether' $conn 'Rps'
        $baseCpu = & $medianOf 'aether' $conn 'UsCpu'
        $baseP99 = & $medianOf 'aether' $conn 'P99'
        if ($null -eq $baseRps) {
            Write-Host ("  conns={0}: Aether has no usable row, no ratios" -f $conn) -ForegroundColor Yellow
            continue
        }
        foreach ($name in ($wanted | Where-Object { $_ -ne 'aether' })) {
            $rps = & $medianOf $name $conn 'Rps'
            $cpu = & $medianOf $name $conn 'UsCpu'
            $p99 = & $medianOf $name $conn 'P99'
            if ($null -eq $rps) { continue }
            $cpuText = $(if ($baseCpu -gt 0 -and $cpu -gt 0) { "{0:0.00}x" -f ($cpu / $baseCpu) } else { 'n/a' })
            $p99Text = $(if ($baseP99 -gt 0) { "{0:0.00}x" -f ($p99 / $baseP99) } else { 'n/a' })
            $label = $(if ($name -eq 'aether_self') { "$name (harness zero)" } elseif ($cellFor.ContainsKey($name)) { "$name (header cell)" } else { $name })
            Write-Host ("  conns={0,-2} {1,-20}: rps {2}   p99 {3}   cpu/req {4}" -f
                $conn, $label, ("{0:0.00}x" -f ($rps / $baseRps)), $p99Text, $cpuText)
        }
    }
}

# Keyed on the effective request, not on -SelfArm alone: naming aether_self in -Arms is the same
# request (line 162), and a run that measured the zero must not be told it did not.
if ($wantSelf) {
    Write-Host ''
    Write-Host 'aether_self is the same Aether binary measured a second time in this session. Its row'
    Write-Host 'above is what this harness calls zero on this box today; no framework delta may be'
    Write-Host 'announced until it is larger than that.'
} else {
    Write-Host ''
    Write-Host 'No aether_self arm was measured (neither -SelfArm nor aether_self in -Arms), so' -ForegroundColor Yellow
    Write-Host 'nothing printed above is calibrated against this harness''s own zero (the same Aether' -ForegroundColor Yellow
    Write-Host 'binary measured twice in this session). Re-run with -SelfArm before quoting an' -ForegroundColor Yellow
    Write-Host 'Aether-vs-Actix or Aether-vs-Axum delta.' -ForegroundColor Yellow
}

Write-Host ''
if ($needsCell) {
    Write-Host 'Header cells in this round (declared in the comparators README before it ran): the four'
    Write-Host 'aether_* cell arms answer through base (both headers), nid (no X-Request-ID), nct (no'
    Write-Host 'charset suffix) and norm (neither); aether_flat is the same source with the allocation'
    Write-Host 'counter compiled out, aether_base is that source with the counter. The effects are'
    Write-Host 'cell-to-cell within one binary, and the counter''s own cost is aether_base - aether_flat.'
    Write-Host 'The band is aether_self vs aether, as in every round; a cell effect inside it is not'
    Write-Host 'resolved by this round.'
} else {
    Write-Host 'Header asymmetries included in every row (owner option (a) for 2026-11-05): Aether'
    Write-Host 'sends Content-Type: application/json; charset=utf-8 and X-Request-ID, Actix and Axum'
    Write-Host 'send Content-Type: application/json without a request id. These arms were not'
    Write-Host 'normalized; the header cells are a separate experiment (see the comparators README).'
}
Write-Host ("raw rows: {0}" -f (Join-Path $OutDir 'rows.csv'))
Write-Host ("per-arm evidence: {0}\" -f $OutDir)
Write-Host ("programs measured (SHA-256): {0}" -f (Join-Path $OutDir 'binaries.txt'))
Write-Host 'These numbers were produced on this box in this session. They are not published'
Write-Host 'results; the owner re-runs them on his own machine (ruling 2026-10-24).'
exit 0
