#Requires -Version 5.1
<#
.SYNOPSIS
    Applies the comparators README's pre-declared reading rules to a finished compare_arms run.

.DESCRIPTION
    This is an acceptance check, not a measurement. Given a run directory produced by
    compare_arms.ps1, it decides whether that run is certifiable and, only if it is, prints the
    per-arm medians plus the aether/aether_self band and which framework deltas clear it.

    The bars are the ones written down in framework/benchmarks/comparators/README.md BEFORE the
    certified run, implemented here so they are applied the same way every time:

      * every row carries failed=0 and mismatch=0;
      * every row still owns its own <arm>_c<conn>-r<rate>_<rep>_load.txt evidence file, and that
        file has to agree with the row on its verdict, completed/failed/mismatch counts, p50/p99,
        achieved rate, and the rate and connection count in its own header. Existence alone proves
        nothing: a file left behind by another rep of the same shape satisfies Test-Path while
        describing a run this row never made;
      * every row still owns its own <arm>_c<conn>-r<rate>_<rep>_banner.txt, the arm's own statement
        of the port it bound and the worker count the runtime settled on, and the row's BannerWorkers
        column has to be the count that banner reports. The worker count is part of what the row
        says was measured, and a figure the checker never compares is a figure that can be edited;
      * every row's stderr capture exists and is empty. The arms are silent in these rounds, so a
        line in it is a message the row would otherwise hide (a worker panic that unwound while the
        process kept serving is still a rep whose numbers must not enter a table);
      * a header-cell row's `Variant` is the cell its label names AND the cell its own banner
        reports; the counted cells own their allocator record, whose two readings re-derive the
        row's `Allocs` and `AllocsPerReq` through the same function the driver used; and the
        counter-off control carries no such record, because a counter in the build that was meant to
        have none means the two labels ran one binary;
      * a context-switch column, when present, is re-derived from the same raw counter record as
        cpu/req. It is a supporting indicator, never a cause: it counts the process' thread
        switches, not the delivery of an IOCP completion on another thread;
      * every row owns its raw counter record, and a usable row's cpu/req and peak_MB are re-derived
        from it through the same functions the driver built the row with. Those two columns have no
        generator output behind them, so without the record they are figures nothing checks;
      * a row's Usable column is re-derived from its exit code AND its verdict instead of being
        trusted: usability needs exit 0 and "result: PASS", and a row whose exit code contradicts
        its own verdict (the generator's contract is 0<=>PASS, 1 FAIL, 2 NOT-DELIVERED) is refused
        outright, because nothing on it says which of the two happened;
      * every row's Utc parses as a timestamp, because an unreadable one would make the
        self/aether proximity evidence vanish silently;
      * the round carries binaries.txt naming the SHA-256 of every program that ran, so a row is
        traceable to a build rather than to an arm label, and aether_self is provably the same
        binary as aether instead of merely named like a repeat of it. The four counted cell labels
        must share one hash, because a cell effect is one build measured four times and a second
        hash inside the 2x2 puts a rebuild inside it; the counter-off control must carry a
        different hash, or the counter was never compiled out and has no control;
      * every arm at every connection count has at least ceil(MinUsableFraction * Reps) usable reps
        and exactly Reps rows;
      * a connection block has at most MaxRejectedPerBlock rejected rows (default 1). A rejected
        rep never delivered the offered load, so its figures describe a load that was not offered;
        more than one of them in a block makes the block, not just the arm, unreadable;
      * each connection block is offered a single rate and run for a single duration, both across
        the arms in it and within each arm (otherwise it is not one comparison); the rate and
        duration are read from each evidence file's own generator header, not taken from the row.

    A failed bar refuses the run and prints NO medians or deltas: a table read out of a rejected
    run is how a host problem becomes a "framework result".

    The band is |aether_self - aether| / aether at the same shape, per metric. A competitor delta
    is called a candidate only when it is larger than that band IN EACH SHAPE and has the same sign
    in both. This is an advisory yardstick from the README, not a statistical test, and the output
    says so.

    The header cells get their own section and no candidate verdict. Within the counted binary the
    id effect is nid - base, the content-type effect nct - base, the bundle norm - base, and the
    interaction is norm - nid - nct + base. Each is printed against a yardstick that is the larger
    of two things: the self band (times sqrt(2) for the four-term interaction, since an effect is
    the difference of two medians while the interaction is a sum of four) and the range of that
    effect's own input arms across the round's reps. The band alone is a proxy for noise built from
    two medians and can collapse to a few microseconds by chance; when it does, the reps' scatter is
    the only honest measure, and an effect inside it reads "not resolved". The counter's own cost is
    base - flat and the rebuild cost is flat - aether; a cell effect smaller than either is not a
    header effect. None of these numbers says why the gap exists, and a resolved cell effect would
    price only that header.

.PARAMETER RunDir
    Directory holding rows.csv and the per-arm evidence files. Defaults to the driver's default.

.PARAMETER Reps
    The rep count the run was asked for. Defaults to 5, the certified round's count.

.PARAMETER MinUsableFraction
    Fraction of Reps that must be usable in every arm x connection block. Defaults to 0.8 (4 of 5).

.PARAMETER MaxRejectedPerBlock
    Rejected rows a whole connection block may carry before the block itself is unreadable.
    Defaults to 1, matching the comparators README's operational note: one rejected row is absorbed
    by the 4-of-5 bar, more than one means the block is re-run whole at the same rate.

.PARAMETER Arms
    The arms the run was asked for, in canonical order. Defaults to the certified set; a header-cell
    round names all ten labels explicitly.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\check_arms_run.ps1 `
        -RunDir framework\target\compare-arms-2026-11-08
    # accept or reject the certified run, and only then read the deltas

.NOTES
    Exit 0 = certifiable, 1 = rejected (the reasons are printed), 2 = the input itself is missing
    or malformed.

    The bars this script enforces are pinned by framework/tools/tests/check_arms_run_fixtures.ps1,
    which runs it against synthetic run directories where one rule is broken on purpose. A change
    here that stops a bar from biting shows up there as a failed case.
#>
[CmdletBinding()]
param(
    [string]$RunDir = '',
    [int]$Reps = 5,
    [double]$MinUsableFraction = 0.8,
    [int]$MaxRejectedPerBlock = 1,
    [string]$Arms = 'aether,aether_self,actix,axum,null'
)

$ErrorActionPreference = 'Stop'

if (-not $RunDir) {
    $RunDir = Join-Path (Split-Path -Parent $PSScriptRoot) 'target\compare-arms'
}
$csv = Join-Path $RunDir 'rows.csv'
if (-not (Test-Path $csv)) {
    Write-Host ("rows.csv is missing: {0}" -f $csv) -ForegroundColor Red
    exit 2
}
if ($Reps -lt 1 -or $MinUsableFraction -le 0 -or $MinUsableFraction -gt 1 -or $MaxRejectedPerBlock -lt 0) {
    Write-Host '-Reps must be >= 1, -MinUsableFraction in (0,1] and -MaxRejectedPerBlock >= 0.' -ForegroundColor Red
    exit 2
}

$rows = @(Import-Csv -Path $csv)
if ($rows.Count -eq 0) {
    Write-Host 'rows.csv has no rows' -ForegroundColor Red
    exit 2
}

$required = @('Arm', 'Rep', 'Exit', 'Utc', 'Connections', 'OfferedRate', 'Rps', 'P50', 'P99', 'UsCpu',
    'PeakRssMb', 'Failed', 'Mismatch', 'Result', 'BannerWorkers', 'Usable')
$columns = @($rows[0].PSObject.Properties.Name)
# Optional on purpose: the first two rounds on this box predate the column, and refusing them
# outright would throw away rows that are still rejectable-or-acceptable on their own terms. Their
# rejections simply cannot be attributed, which the notice below says.
$hasHostCpu = $columns -contains 'HostCpu'
$missingCols = @($required | Where-Object { $columns -notcontains $_ })
if ($missingCols.Count -gt 0) {
    Write-Host ("rows.csv is missing column(s): {0}" -f ($missingCols -join ', ')) -ForegroundColor Red
    Write-Host '  this file was not written by the current compare_arms.ps1 - re-run, do not read it'
    exit 2
}

# The instrument columns are optional for the same reason HostCpu is - every certified round up to
# 2026-11-08 predates them - but a round that asks for a header-cell or control arm cannot be read
# without them, which the per-row loop refuses rather than skipping in silence.
$hasVariant = $columns -contains 'Variant'
$hasAllocs = $columns -contains 'Allocs'
$hasCtx = $columns -contains 'CtxSwitch'

# A damaged file must not read as a rejected run: exit 1 means "re-run the round", exit 2 means
# "this file is wrong". These are the columns the bars read as numbers; anything else is caught
# later by the per-row evidence comparison.
$intCols = @('Rep', 'Exit', 'Connections', 'Completed', 'Failed', 'Mismatch', 'P50', 'P99')
$dblCols = @('OfferedRate', 'Rps', 'UsCpu', 'PeakRssMb')
foreach ($r in $rows) {
    foreach ($col in $intCols) {
        $n = 0
        if (-not [int]::TryParse("$($r.$col)", [ref]$n)) {
            Write-Host ("rows.csv is malformed: c{0} {1} rep {2} has {3}='{4}', not an integer" -f
                $r.Connections, $r.Arm, $r.Rep, $col, $r.$col) -ForegroundColor Red
            exit 2
        }
    }
    foreach ($col in $dblCols) {
        $d = 0.0
        if (-not [double]::TryParse("$($r.$col)", [ref]$d)) {
            Write-Host ("rows.csv is malformed: c{0} {1} rep {2} has {3}='{4}', not a number" -f
                $r.Connections, $r.Arm, $r.Rep, $col, $r.$col) -ForegroundColor Red
            exit 2
        }
    }
    # The instrument columns are empty on an arm that carries no instrument, so empty is read as
    # "absent", not as zero; anything non-empty still has to be a number before any bar divides it.
    foreach ($col in @('Allocs', 'AllocsPerReq', 'CtxSwitch', 'CtxSwitchPerReq')) {
        if ($columns -notcontains $col) { continue }
        $raw = "$($r.$col)"
        if ($raw -eq '') { continue }
        $d = 0.0
        if (-not [double]::TryParse($raw, [ref]$d)) {
            Write-Host ("rows.csv is malformed: c{0} {1} rep {2} has {3}='{4}', not a number" -f
                $r.Connections, $r.Arm, $r.Rep, $col, $raw) -ForegroundColor Red
            exit 2
        }
    }
}

$problems = @()
function Add-Problem { param([string]$Text) $script:problems += $Text }

$inv = [System.Globalization.CultureInfo]::InvariantCulture

# The header-cell round's own labels. These are the declared experiment, so they are pinned here
# rather than inferred from the rows: a row filed under a cell label is checked against the cell
# that label promises, including the counter-off control, which serves base through a build that
# must not carry the instrument.
$cellVariant = @{
    aether_flat = 'base'
    aether_base = 'base'
    aether_nid  = 'nid'
    aether_nct  = 'nct'
    aether_norm = 'norm'
}
# Only the counted build answers /__alloc; the counter-off control must not own a record at all.
$allocArms = @('aether_base', 'aether_nid', 'aether_nct', 'aether_norm')
$controlArms = @('aether_flat', 'aether_base', 'aether_nid', 'aether_nct', 'aether_norm')

# The median is not defined here. load_arm.ps1 owns the one definition both tables use, so the
# driver's summary and this checker's cannot print two different numbers for the same rows when an
# even number of reps is usable. Dot-sourcing that file only defines functions; it runs no arm.
# A missing library is exit 2 (malformed input), not a rejected round: no bar was applied at all.
$lib = Join-Path $PSScriptRoot 'load_arm.ps1'
if (-not (Test-Path $lib)) {
    Write-Host ("load_arm.ps1 is missing beside this checker ({0}) - the shared median is undefined" -f $lib) -ForegroundColor Red
    exit 2
}
. $lib

# Each row's evidence text is kept: the block section quotes a rejected row's own verdict sentence
# straight out of it, so the reason printed is the generator's, not a paraphrase. The duration each
# report declares comes along, so one block can be shown to be one comparison.
$loadByStem = @{}
$durationByStem = @{}
foreach ($r in $rows) {
    if ([int]$r.Failed -ne 0 -or [int]$r.Mismatch -ne 0) {
        Add-Problem ("c{0} r{1} {2} rep {3}: failed={4} mismatch={5} - a row that returned wrong or missing answers cannot be read" -f
            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.Failed, $r.Mismatch)
    }
    # The column is a convenience, not an authority. A rep that did not get the generator's own PASS
    # is unusable whatever `Usable` claims, so usability is re-derived here from BOTH the exit code
    # and the verdict, and the column is checked against the re-derivation - this is the rule that
    # failed=0 does not override NOT-DELIVERED, applied to the column that stands in for it.
    $rederived = ([int]$r.Exit -eq 0 -and "$($r.Result)" -eq 'PASS')
    $claimed = ("$($r.Usable)" -eq 'True')
    if ($rederived -ne $claimed) {
        Add-Problem ("c{0} r{1} {2} rep {3}: the Usable column says {4} but exit {5} and result '{6}' say {7} - usability is re-derived from those two" -f
            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep,
            $(if ($claimed) { 'usable' } else { 'not usable' }), $r.Exit, $r.Result,
            $(if ($rederived) { 'usable' } else { 'not usable' }))
    }
    # The generator's contract is exit 0 <=> "result: PASS" (1 FAIL, 2 NOT-DELIVERED). A row where
    # the exit code and the verdict point different ways is not a rejected rep or a good one: the
    # two statements about it are incompatible, and nothing on the row says which one happened.
    $knownVerdict = @('PASS', 'FAIL', 'NOT-DELIVERED') -contains "$($r.Result)"
    if ($knownVerdict -and (([int]$r.Exit -eq 0) -ne ("$($r.Result)" -eq 'PASS'))) {
        Add-Problem ("c{0} r{1} {2} rep {3}: exit {4} but the generator's verdict is '{5}' - the exit code and its own result disagree" -f
            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.Exit, $r.Result)
    }
    $stem = "{0}_c{1}-r{2}_{3}" -f $r.Arm, $r.Connections, $r.OfferedRate, $r.Rep
    # The self/aether pair gap is the run's evidence that a pair sat close enough in time to read as
    # one machine state. An unparseable Utc would make that evidence disappear without a word, and
    # the run would still print its band as if proximity had been checked.
    $stamp = [datetime]::MinValue
    if (-not [datetime]::TryParse("$($r.Utc)", [ref]$stamp)) {
        Add-Problem ("c{0} r{1} {2} rep {3}: Utc '{4}' is not a timestamp - the self/aether proximity evidence cannot be read" -f
            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.Utc)
    }
    # The banner is the arm's own statement of what it became: the port it bound and the worker count
    # the runtime actually settled on. The row quotes that count in BannerWorkers, so the two have to
    # be the same number - otherwise the row describes a process that was never started. Both lines
    # are required, because any text at the right path would satisfy an existence test.
    $bannerPath = Join-Path $RunDir "$stem`_banner.txt"
    # Reset first: the cell check below reads this variable, and a missing file must not leave the
    # previous row's banner in it - a cell label would then be checked against another rep's banner.
    $banner = $null
    if (-not (Test-Path $bannerPath)) {
        Add-Problem ("{0}: its own startup banner ({0}_banner.txt) is missing" -f $stem)
    } else {
        $banner = Get-Content -Path $bannerPath -Raw -ErrorAction SilentlyContinue
        if (-not $banner -or $banner -notmatch 'http://0\.0\.0\.0:\d+') {
            Add-Problem ("{0}: its banner does not name the port the arm bound - that file is not an arm banner" -f $stem)
        }
        if ($banner -match 'Workers     : (\d+) \(') {
            $bannerSeen = $Matches[1]
            if ("$($r.BannerWorkers)" -ne $bannerSeen) {
                Add-Problem ("c{0} r{1} {2} rep {3}: the row says BannerWorkers '{4}', its own banner reports '{5}' - the row and the arm it ran disagree" -f
                    $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.BannerWorkers, $bannerSeen)
            }
        } else {
            Add-Problem ("{0}: its banner reports no 'Workers     : N' line - the arm never said what it became" -f $stem)
        }
    }
    # A cell arm's identity is three statements that must agree: the cell its label promises, the
    # cell the row quotes, and the cell its own banner prints. A binary that ignores AETHER_ARM_CELL,
    # or two labels pointed at one build, would otherwise produce a table whose columns are cells in
    # name only. The counter-off control also has a cell (it serves base), so it is checked here too.
    if ($cellVariant.ContainsKey("$($r.Arm)")) {
        $wantCell = $cellVariant["$($r.Arm)"]
        if (-not $hasVariant) {
            Add-Problem ("c{0} r{1} {2} rep {3}: rows.csv has no Variant column, so a header-cell arm cannot be told from any other build" -f
                $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep)
        } else {
            if ("$($r.Variant)" -ne $wantCell) {
                Add-Problem ("c{0} r{1} {2} rep {3}: the '{4}' label promises cell '{5}' but the row says it served '{6}' - the label and the row disagree" -f
                    $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.Arm, $wantCell, $r.Variant)
            }
            $bannerVariant = ''
            if ($banner -and $banner -match 'Variant:\s*(\w+)') { $bannerVariant = $Matches[1] }
            if (-not $bannerVariant) {
                Add-Problem ("{0}: its banner has no 'Variant:' line, so the arm never stated the cell it served" -f $stem)
            } elseif ($bannerVariant -ne $wantCell) {
                Add-Problem ("c{0} r{1} {2} rep {3}: its banner reports variant '{4}', but the label promises '{5}' - the binary that ran is not the cell it is filed under" -f
                    $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $bannerVariant, $wantCell)
            }
        }
    } elseif ($hasVariant -and "$($r.Variant)" -ne 'n/a') {
        Add-Problem ("c{0} r{1} {2} rep {3}: the row reports variant '{4}' but this arm has no header cell - a cell build ran under a label that is not a cell" -f
            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.Variant)
    }
    # The stderr capture is the other half of what the arm said about itself: the banner is what it
    # became, this is what it complained about. Every arm in these rounds is silent (the pilot and
    # the rejected round both wrote 100 empty captures), so a line here is a message the row would
    # otherwise hide - a worker panic that unwound while the process kept serving is exactly a rep
    # whose numbers must not enter a table. The first line is quoted, because "non-empty" alone
    # would send the reader to an unrelated question.
    $errPath = Join-Path $RunDir "$stem`_stderr.txt"
    if (-not (Test-Path $errPath)) {
        Add-Problem ("{0}: its stderr capture ({0}_stderr.txt) is missing" -f $stem)
    } else {
        $errText = Get-Content -Path $errPath -Raw -ErrorAction SilentlyContinue
        if ($errText -and $errText.Trim()) {
            $firstErr = (@($errText -split "`r?`n" | Where-Object { $_.Trim() }) | Select-Object -First 1).Trim()
            Add-Problem ("{0}: the arm wrote to stderr while it was measured: '{1}' - a rep that printed something is not a clean rep" -f $stem, $firstErr)
        }
    }
    # cpu/req and peak_MB are the two table figures no generator output carries. The driver records
    # the raw counters it read beside every rep, so a usable row's values are re-derived here through
    # the same functions rather than trusted. A rejected row's figures never enter the table, so its
    # record is required to exist but is not compared.
    $countersPath = Join-Path $RunDir "$stem`_counters.txt"
    if (-not (Test-Path $countersPath)) {
        Add-Problem ("{0}: its raw counter record ({0}_counters.txt) is missing - cpu/req and peak_MB cannot be re-derived" -f $stem)
    } else {
        $ctext = Get-Content -Path $countersPath -Raw -ErrorAction SilentlyContinue
        $cCpu = 0.0; $cRss = 0.0
        $hasCpu = $false; $hasRss = $false
        if ($ctext) {
            if ($ctext -match 'cpu_seconds=(\S+)') {
                $hasCpu = [double]::TryParse($Matches[1], [System.Globalization.NumberStyles]::Float,
                    [System.Globalization.CultureInfo]::InvariantCulture, [ref]$cCpu)
            }
            if ($ctext -match 'peak_working_set_bytes=(\S+)') {
                $hasRss = [double]::TryParse($Matches[1], [System.Globalization.NumberStyles]::Float,
                    [System.Globalization.CultureInfo]::InvariantCulture, [ref]$cRss)
            }
        }
        if (-not ($hasCpu -and $hasRss)) {
            Add-Problem ("{0}: its counter record carries no cpu_seconds/peak_working_set_bytes - the row's cpu/req and peak_MB have no source" -f $stem)
        } elseif ($rederived) {
            $wantCpu = Get-UsCpu -CpuSeconds $cCpu -Completed ([int]$r.Completed)
            $wantRss = Get-RssMb -Bytes $cRss
            # Half the printed resolution: both sides round to one decimal, so a smaller difference
            # is display, not measurement.
            if ([math]::Abs([double]$r.UsCpu - $wantCpu) -gt 0.05 -or
                [math]::Abs([double]$r.PeakRssMb - $wantRss) -gt 0.05) {
                Add-Problem ("c{0} r{1} {2} rep {3}: the row says cpu/req {4} and peak {5} MB, its own counters give {6} and {7} - the row and its own measurement disagree" -f
                    $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.UsCpu, $r.PeakRssMb, $wantCpu, $wantRss)
            }
        }
        # Context switches, re-derived from the same raw record. The driver writes the line only when
        # both samples were readable, so a row carrying a count with no line is a column with no
        # source. It is compared like cpu/req and never called a cause: this is the process' own thread
        # switching across the rep, which cannot distinguish a completion delivered on another thread
        # from any other switch.
        if ($hasCtx) {
            $ctxVal = $null
            if ($ctext -and $ctext -match 'ctx_switches=(\S+)') {
                $tmp = 0.0
                if ([double]::TryParse($Matches[1], [System.Globalization.NumberStyles]::Float, $inv, [ref]$tmp)) { $ctxVal = $tmp }
            }
            if ($null -eq $ctxVal) {
                if ("$($r.CtxSwitch)" -ne '') {
                    Add-Problem ("{0}: the row carries a context-switch count its own counter record does not - the column has no source" -f $stem)
                }
            } elseif ("$($r.CtxSwitch)" -eq '' -or [math]::Abs([double]$r.CtxSwitch - $ctxVal) -gt 0.5) {
                Add-Problem ("c{0} r{1} {2} rep {3}: the row says {4} context switches, its own counters give {5} - the row and its own measurement disagree" -f
                    $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.CtxSwitch, $ctxVal)
            } elseif ($rederived) {
                $wantCtx = Get-CtxSwitchPerReq -Switches $ctxVal -Completed ([int]$r.Completed)
                if ("$($r.CtxSwitchPerReq)" -eq '' -or
                    [math]::Abs([double]$r.CtxSwitchPerReq - $wantCtx) -gt 0.0005) {
                    Add-Problem ("c{0} r{1} {2} rep {3}: the row says {4} context switches/request, its own counters give {5} - the ratio and its own record disagree" -f
                        $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.CtxSwitchPerReq, $wantCtx)
                }
            }
        }
    }
    # The allocator's two readings. Allocs and AllocsPerReq have no generator output behind them, so
    # they are re-derived from the record the driver wrote. Only the counted build carries the
    # instrument: the counter-off control owning a record means the two labels ran one instrumented
    # binary, and a shipped/competitor arm carrying a count means the instrument is in a build that
    # must not have it.
    $allocPath = Join-Path $RunDir "$stem`_alloc.txt"
    $counted = $allocArms -contains "$($r.Arm)"
    if ($counted) {
        if (-not $hasAllocs) {
            Add-Problem ("c{0} r{1} {2} rep {3}: rows.csv has no Allocs column, so a counted arm's instrument is unreadable" -f
                $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep)
        } elseif (-not (Test-Path $allocPath)) {
            Add-Problem ("{0}: its allocator record ({0}_alloc.txt) is missing - Allocs and AllocsPerReq cannot be re-derived" -f $stem)
        } else {
            $atext = Get-Content -Path $allocPath -Raw -ErrorAction SilentlyContinue
            $aBefore = $null; $aAfter = $null; $aDone = -1
            if ($atext -match 'allocs_before=(\S+)') {
                $tmp = 0.0
                if ([double]::TryParse($Matches[1], [System.Globalization.NumberStyles]::Float, $inv, [ref]$tmp)) { $aBefore = $tmp }
            }
            if ($atext -match 'allocs_after=(\S+)') {
                $tmp = 0.0
                if ([double]::TryParse($Matches[1], [System.Globalization.NumberStyles]::Float, $inv, [ref]$tmp)) { $aAfter = $tmp }
            }
            if ($atext -match 'completed=(\d+)') { $aDone = [int]$Matches[1] }
            if ($null -eq $aBefore -or $null -eq $aAfter) {
                Add-Problem ("{0}: its allocator record carries no allocs_before/allocs_after - Allocs has no source" -f $stem)
            } else {
                $wantAllocs = $aAfter - $aBefore
                if ("$($r.Allocs)" -eq '' -or [math]::Abs([double]$r.Allocs - $wantAllocs) -gt 0.5) {
                    Add-Problem ("c{0} r{1} {2} rep {3}: the row says {4} allocations, its own record gives {5} - the row and its own instrument disagree" -f
                        $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.Allocs, $wantAllocs)
                }
                if ($aDone -ne [int]$r.Completed) {
                    Add-Problem ("{0}: its allocator record names completed={1} but the row's generator output says {2} - the record is another rep's" -f
                        $stem, $aDone, $r.Completed)
                } elseif ($rederived) {
                    $wantRatio = Get-AllocsPerReq -Allocs $wantAllocs -Completed ([int]$r.Completed)
                    if ("$($r.AllocsPerReq)" -eq '' -or
                        [math]::Abs([double]$r.AllocsPerReq - $wantRatio) -gt 0.0005) {
                        Add-Problem ("c{0} r{1} {2} rep {3}: the row says {4} allocations/request, its own record gives {5} - the ratio and its own instrument disagree" -f
                            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep, $r.AllocsPerReq, $wantRatio)
                    }
                }
            }
        }
    } elseif (Test-Path $allocPath) {
        Add-Problem ("{0}: the counter-off control owns an allocator record - the labels that were meant to differ ran one instrumented binary" -f $stem)
    } elseif ($hasAllocs -and "$($r.Allocs)" -ne '') {
        Add-Problem ("c{0} r{1} {2} rep {3}: the row carries an allocation count on an arm that has no instrument - the counter is in the wrong build" -f
            $r.Connections, $r.OfferedRate, $r.Arm, $r.Rep)
    }
    $loadPath = Join-Path $RunDir "$stem`_load.txt"
    if (-not (Test-Path $loadPath)) {
        Add-Problem ("{0}: its own generator output ({0}_load.txt) is missing" -f $stem)
        continue
    }
    $text = Get-Content -Path $loadPath -Raw -ErrorAction SilentlyContinue
    if (-not $text) {
        Add-Problem ("{0}: its own generator output ({0}_load.txt) is empty" -f $stem)
        continue
    }
    $loadByStem[$stem] = $text

    # The evidence has to be the report this row quotes, not merely a file at the right path. A rep
    # that was re-run into the same directory would leave a file that exists and still shows a
    # different run; only the numbers identify which run it is.
    $hdrRate = 0.0; $hdrConns = 0; $hdrDuration = 0
    if ($text -match 'rate=([0-9.]+)/s[^\r\n]*?duration=(\d+)s[^\r\n]*?connections=(\d+)') {
        $hdrRate = [double]$Matches[1]; $hdrDuration = [int]$Matches[2]; $hdrConns = [int]$Matches[3]
    } else {
        Add-Problem ("{0}: its generator output has no rate/duration/connections header - it is not a whole report" -f $stem)
        continue
    }
    $durationByStem[$stem] = $hdrDuration
    $eResult = ''
    if ($text -match 'result: (\w[\w-]*)') { $eResult = $Matches[1] }
    else {
        Add-Problem ("{0}: its generator output has no verdict line - it is not a whole report" -f $stem)
        continue
    }
    $eCompleted = -1; $eFailed = -1; $eMismatch = -1
    if ($text -match 'scheduled=\d+ started=\d+ completed=(\d+) failed=(\d+) mismatch=(\d+)') {
        $eCompleted = [int]$Matches[1]; $eFailed = [int]$Matches[2]; $eMismatch = [int]$Matches[3]
    } else {
        Add-Problem ("{0}: its generator output has no completed/failed/mismatch counters - it is not a whole report" -f $stem)
        continue
    }
    $eP50 = -1; $eP99 = -1
    if ($text -match 'latency_us: p50=(\d+) p95=\d+ p99=(\d+)') {
        $eP50 = [int]$Matches[1]; $eP99 = [int]$Matches[2]
    } else {
        Add-Problem ("{0}: its generator output has no latency line - it is not a whole report" -f $stem)
        continue
    }
    # The achieved rate is the generator's own division of completed answers by wall time. It is
    # compared like every other number on the row, so an edited Rps cannot inflate the table.
    $eRps = -1.0
    if ($text -match 'wall_s=[0-9.]+ achieved_rps=([0-9.]+)') {
        $eRps = [double]$Matches[1]
    } else {
        Add-Problem ("{0}: its generator output has no wall/achieved-rate line - it is not a whole report" -f $stem)
        continue
    }
    $disagree = @()
    # The generator prints a fractional rate to one decimal, so a ceiling rung can read 0.05 away
    # from the row's own figure; ladder rungs are at least a factor apart, so 0.05 separates them.
    if ([math]::Abs($hdrRate - [double]$r.OfferedRate) -gt 0.05) {
        $disagree += "rate header $hdrRate vs row $($r.OfferedRate)"
    }
    if ($hdrConns -ne [int]$r.Connections) { $disagree += "connections header $hdrConns vs row $($r.Connections)" }
    if ([math]::Abs($eRps - [double]$r.Rps) -gt 0.05) { $disagree += "rps $($r.Rps)/$eRps" }
    if ("$($r.Result)" -ne $eResult) { $disagree += "result $($r.Result)/$eResult" }
    if ([int]$r.Completed -ne $eCompleted) { $disagree += "completed $($r.Completed)/$eCompleted" }
    if ([int]$r.Failed -ne $eFailed) { $disagree += "failed $($r.Failed)/$eFailed" }
    if ([int]$r.Mismatch -ne $eMismatch) { $disagree += "mismatch $($r.Mismatch)/$eMismatch" }
    if ([int]$r.P50 -ne $eP50) { $disagree += "p50 $($r.P50)/$eP50" }
    if ([int]$r.P99 -ne $eP99) { $disagree += "p99 $($r.P99)/$eP99" }
    if ($disagree.Count -gt 0) {
        Add-Problem ("{0}: the row and its own generator output disagree ({1}) - that file was written by a different rep" -f
            $stem, ($disagree -join ', '))
    }
}

$wantedArms = @($Arms -split '[,\s]+' | Where-Object { $_ -ne '' })
$presentArms = @($rows | ForEach-Object { $_.Arm } | Select-Object -Unique)
foreach ($name in $wantedArms) {
    if ($presentArms -notcontains $name) { Add-Problem ("arm '{0}' has no rows at all" -f $name) }
}
foreach ($name in $presentArms) {
    if ($wantedArms -notcontains $name) { Add-Problem ("arm '{0}' was not requested but has rows" -f $name) }
}

# A row names an arm; it does not name a build. binaries.txt is the round's own statement of the
# SHA-256 of every program that ran, written by the driver before the first arm. Without it a
# certified row cannot be traced to a binary, and "the aether_self arm" is only a label.
$binFile = Join-Path $RunDir 'binaries.txt'
$binHash = @{}
$binPath = @{}
if (-not (Test-Path $binFile)) {
    Add-Problem ("binaries.txt is missing - without it every row names an arm but not the build that produced it")
} else {
    foreach ($line in (Get-Content -Path $binFile)) {
        if (-not $line.Trim()) { continue }
        $parts = $line -split '\|'
        if ($parts.Count -ne 5 -or $parts[1] -notmatch '^[0-9a-fA-F]{64}$') {
            Add-Problem ("binaries.txt line '{0}' is not '<name>|<sha256>|<bytes>|<utc>|<path>'" -f $line)
            continue
        }
        # A repeated name would make "the binary for this arm" depend on line order.
        if ($binHash.ContainsKey($parts[0])) {
            Add-Problem ("binaries.txt names '{0}' more than once - the same arm cannot be two binaries" -f $parts[0])
            continue
        }
        $binHash[$parts[0]] = $parts[1].ToLowerInvariant()
        $binPath[$parts[0]] = $parts[4]
    }
    foreach ($name in $wantedArms) {
        if (-not $binHash.ContainsKey($name)) {
            Add-Problem ("binaries.txt does not name the '{0}' arm - that row cannot be traced to a build" -f $name)
        }
    }
    if (-not $binHash.ContainsKey('loadgen')) {
        Add-Problem ('binaries.txt does not name the load generator - the offered load has no recorded program')
    }
    # The self arm is the same Aether binary under a second label; a different hash means the
    # harness's zero is not a repeat measurement of one program, which is its entire meaning.
    if ($binHash.ContainsKey('aether') -and $binHash.ContainsKey('aether_self') -and
        $binHash['aether'] -ne $binHash['aether_self']) {
        Add-Problem ('aether_self is a different binary from aether - the harness zero is not the same program measured twice')
    }
    # The 2x2 is one build measured four times. A second hash inside it would put a rebuild inside a
    # cell effect, which is the one thing the four labels exist to exclude. The counter-off control
    # has to be a different build, or the counter was never compiled out and has no control.
    $cellLabels = @($allocArms | Where-Object { $binHash.ContainsKey($_) })
    if ($cellLabels.Count -gt 1) {
        $distinct = @($cellLabels | ForEach-Object { $binHash[$_] } | Sort-Object -Unique)
        if ($distinct.Count -gt 1) {
            Add-Problem ('the cell arms carry {0} different binaries ({1}) - a cell effect has to be one build measured four times' -f
                $distinct.Count, ($cellLabels -join ', '))
        }
    }
    if ($binHash.ContainsKey('aether_flat') -and $cellLabels.Count -gt 0 -and
        $binHash['aether_flat'] -eq $binHash[$cellLabels[0]]) {
        Add-Problem ('aether_flat and the counted cells are the same binary - the counter was not compiled out, so its own cost has no control')
    }
}

$conns = @($rows | ForEach-Object { [int]$_.Connections } | Sort-Object -Unique)
$needed = [int][math]::Ceiling($Reps * $MinUsableFraction)

Write-Host ("checking {0}" -f $csv)
Write-Host ("  {0} row(s), {1} connection shape(s), expected {2} reps x {3} arm(s)" -f
    $rows.Count, $conns.Count, $Reps, $wantedArms.Count)
if (-not $hasHostCpu) {
    Write-Host '  no HostCpu column (written by an older driver): a rejected rep here cannot be read'
    Write-Host '  as busy-box or idle-box; re-run with the current compare_arms.ps1 to record it' -ForegroundColor Yellow
}
# Context, not a bar: the recorded hash is what produced these rows, and it stays true even if the
# binary was rebuilt afterwards. The count is printed so a reader can see whether the files on
# disk are still the ones measured instead of assuming it.
if (Test-Path $binFile) {
    $still = 0
    foreach ($name in @($binHash.Keys)) {
        $p = $binPath[$name]
        if ($p -and (Test-Path $p)) {
            $now = (Get-FileHash -Algorithm SHA256 -Path $p).Hash.ToLowerInvariant()
            if ($now -eq $binHash[$name]) { $still++ }
        }
    }
    Write-Host ("  binaries: {0} program(s) fingerprinted in binaries.txt; {1} still match the file on disk" -f
        $binHash.Count, $still)
}
Write-Host ''
Write-Host ("  {0,-12} {1,6} {2,5} {3,7} {4,6} {5,9}" -f 'arm', 'conns', 'rows', 'usable', 'rate', 'verdict')

foreach ($conn in $conns) {
    foreach ($name in $wantedArms) {
        $block = @($rows | Where-Object { $_.Arm -eq $name -and [int]$_.Connections -eq $conn })
        if ($block.Count -eq 0) { continue }
        $usable = @($block | Where-Object { $_.Usable -eq 'True' })
        $rates = @($block | ForEach-Object { [double]$_.OfferedRate } | Sort-Object -Unique)
        $repsSeen = @($block | ForEach-Object { [int]$_.Rep } | Sort-Object -Unique)
        $ok = $true
        if ($block.Count -ne $Reps) {
            Add-Problem ("c{0} {1}: {2} row(s), expected exactly {3}" -f $conn, $name, $block.Count, $Reps)
            $ok = $false
        }
        if ($repsSeen.Count -ne $Reps) {
            Add-Problem ("c{0} {1}: rep numbers {2} - a repeated or missing rep was overwritten" -f
                $conn, $name, ($repsSeen -join ','))
            $ok = $false
        }
        if ($rates.Count -ne 1) {
            Add-Problem ("c{0} {1}: offered rates {2} in one block - this is not one comparison" -f
                $conn, $name, ($rates -join ','))
            $ok = $false
        }
        $durations = @($block | ForEach-Object {
            $s = "{0}_c{1}-r{2}_{3}" -f $_.Arm, $_.Connections, $_.OfferedRate, $_.Rep
            if ($durationByStem.ContainsKey($s)) { $durationByStem[$s] } } | Sort-Object -Unique)
        if ($durations.Count -gt 1) {
            Add-Problem ("c{0} {1}: durations {2}s in one block - this is not one comparison" -f
                $conn, $name, ($durations -join ','))
            $ok = $false
        }
        if ($usable.Count -lt $needed) {
            Add-Problem ("c{0} {1}: {2} of {3} usable, needs {4}" -f $conn, $name, $usable.Count, $Reps, $needed)
            $ok = $false
        }
        # usable of the rows present, not of the expected count: a block that is the wrong size is
        # already named below, and "10/5" would read as a broken ratio instead of 10 rows kept.
        Write-Host ("  {0,-12} {1,6} {2,5} {3,7} {4,6} {5,9}" -f
            $name, $conn, $block.Count, ("{0}/{1}" -f $usable.Count, $block.Count),
            $(if ($rates.Count -eq 1) { $rates[0] } else { 'mixed' }),
            $(if ($ok) { 'ok' } else { 'REJECTED' })) -ForegroundColor $(if ($ok) { 'Gray' } else { 'Red' })
    }
    # One block is one comparison, and that holds across arms as well as within an arm: two arms
    # offered different rates (or run for different durations) in the same connection block were
    # never measured against each other, so no delta printed from that block means anything. The
    # per-arm loops above cannot see this, because each arm is internally consistent by then.
    $blockAll = @($rows | Where-Object { [int]$_.Connections -eq $conn })
    $blockRates = @($blockAll | ForEach-Object { [double]$_.OfferedRate } | Sort-Object -Unique)
    $blockDurations = @($blockAll | ForEach-Object {
        $s = "{0}_c{1}-r{2}_{3}" -f $_.Arm, $_.Connections, $_.OfferedRate, $_.Rep
        if ($durationByStem.ContainsKey($s)) { $durationByStem[$s] } } | Sort-Object -Unique)
    if ($blockRates.Count -ne 1) {
        Add-Problem ("c{0}: arms were offered rates {1} - the block is not one comparison" -f
            $conn, ($blockRates -join ','))
    }
    if ($blockDurations.Count -ne 1) {
        Add-Problem ("c{0}: arms ran for durations {1} - the block is not one comparison" -f
            $conn, (@($blockDurations | ForEach-Object { "{0}s" -f $_ }) -join ','))
    }
    # A rejected rep never delivered the offered load, so the block itself is suspect once more than
    # one row is missing: that is the README's re-run bar, independent of which arm lost the row.
    $blockRejected = @($blockAll | Where-Object { $_.Usable -ne 'True' })
    $blockOk = $blockRejected.Count -le $MaxRejectedPerBlock -and
        $blockRates.Count -eq 1 -and $blockDurations.Count -eq 1
    if ($blockRejected.Count -gt $MaxRejectedPerBlock) {
        Add-Problem ("c{0}: {1} rejected row(s) in the block, more than the declared {2} - re-run the block whole at the same rate, do not read it" -f
            $conn, $blockRejected.Count, $MaxRejectedPerBlock)
    }
    # The block's own shape is printed, not just the rejection count: a reader has to be able to see
    # that every arm got the same rate and the same duration without opening the evidence files.
    $rateLabel = if ($blockRates.Count -eq 1) { "{0}/s" -f $blockRates[0] } else { 'mixed rates {0}/s' -f ($blockRates -join '/') }
    $durLabel = if ($blockDurations.Count -eq 1) { "{0}s" -f $blockDurations[0] } else { 'mixed durations {0}' -f (@($blockDurations | ForEach-Object { "{0}s" -f $_ }) -join '/') }
    Write-Host ("  block c{0}: {1} x {2}, {3}/{4} rejected (declared max {5})" -f
        $conn, $rateLabel, $durLabel, $blockRejected.Count, $blockAll.Count, $MaxRejectedPerBlock) -ForegroundColor $(if ($blockOk) { 'Gray' } else { 'Red' })
    # The box's own utilization says whether a rejected rep ran on a busy machine or an idle one.
    # It does not rescue the row: a rep that did not deliver the offered load is still rejected.
    $boxMedian = $null
    if ($hasHostCpu) {
        $blockBox = @($blockAll | ForEach-Object { "$($_.HostCpu)" } |
            Where-Object { $_ -ne '' } | ForEach-Object { [double]$_ })
        if ($blockBox.Count -gt 0) {
            $boxMedian = Get-Median -Values $blockBox
            Write-Host ("    box CPU over this block: median {0}% max {1}% ({2} of {3} rows read it)" -f
                $boxMedian, (($blockBox | Measure-Object -Maximum).Maximum), $blockBox.Count, $blockAll.Count)
        } else {
            Write-Host '    box CPU: the counter returned nothing for this block' -ForegroundColor Yellow
        }
    }
    # Quoted straight from the row's own evidence file, so the reason is the generator's sentence
    # rather than this checker's reading of it.
    foreach ($rr in $blockRejected) {
        $rStem = "{0}_c{1}-r{2}_{3}" -f $rr.Arm, $rr.Connections, $rr.OfferedRate, $rr.Rep
        $boxNote = ''
        if ($hasHostCpu -and "$($rr.HostCpu)" -ne '') {
            $boxNote = ", box CPU $($rr.HostCpu)%"
            if ($null -ne $boxMedian) { $boxNote += " (block median $boxMedian%)" }
        }
        Write-Host ("    rejected c{0} {1} rep {2}: exit {3} {4}{5}" -f
            $conn, $rr.Arm, $rr.Rep, $rr.Exit, $rr.Result, $boxNote) -ForegroundColor Yellow
        if ($loadByStem.ContainsKey($rStem) -and $loadByStem[$rStem] -match '(?m)^result: (.+)$') {
            Write-Host ("      generator's own words: {0}" -f $Matches[1].Trim()) -ForegroundColor Yellow
        }
    }
}

if ($problems.Count -gt 0) {
    Write-Host ''
    Write-Host ("NOT CERTIFIABLE - {0} problem(s):" -f $problems.Count) -ForegroundColor Red
    foreach ($p in $problems) { Write-Host ("  - {0}" -f $p) -ForegroundColor Red }
    Write-Host ''
    Write-Host 'No medians and no deltas are printed: a rejected run is re-run, not read. If this'
    Write-Host 'keeps happening on an idle host, the finding is about the host or the generator.'
    exit 1
}

# Acceptance passed. Only now compute, from usable reps of the single delivered rate per block.
$metrics = @(
    @{ Key = 'P50'; Label = 'p50' },
    @{ Key = 'P99'; Label = 'p99' },
    @{ Key = 'Cpu'; Label = 'cpu/req' },
    @{ Key = 'Rss'; Label = 'peak_MB' }
)
$stats = @{}
foreach ($conn in $conns) {
    foreach ($name in $wantedArms) {
        $sel = @($rows | Where-Object { $_.Arm -eq $name -and [int]$_.Connections -eq $conn -and $_.Usable -eq 'True' })
        if ($sel.Count -eq 0) { continue }
        # An empty instrument column is absence, not zero: [double]'' is 0.0, which would print
        # "this arm allocated nothing" - the opposite claim. Filtered, never coerced.
        $allocVals = @($sel | ForEach-Object { "$($_.AllocsPerReq)" } | Where-Object { $_ -ne '' } | ForEach-Object { [double]$_ })
        $ctxVals = @($sel | ForEach-Object { "$($_.CtxSwitchPerReq)" } | Where-Object { $_ -ne '' } | ForEach-Object { [double]$_ })
        # The spread of the reps inside one arm, per metric. A cell effect is read against the larger
        # of two yardsticks - this spread and the aether/aether_self band - because the band is a
        # difference of two medians and can collapse to a few microseconds by chance, at which point
        # the reps' own scatter is the only honest measure of what this round can resolve.
        $spreadOf = {
            param($field)
            $v = @($sel | ForEach-Object { [double]$_.$field })
            if ($v.Count -gt 1) {
                ($v | Measure-Object -Maximum).Maximum - ($v | Measure-Object -Minimum).Minimum
            } else { 0.0 }
        }
        $stats["$name@$conn"] = @{
            P50    = Get-Median -Values ($sel | ForEach-Object { [double]$_.P50 })
            P99    = Get-Median -Values ($sel | ForEach-Object { [double]$_.P99 })
            Rps    = Get-Median -Values ($sel | ForEach-Object { [double]$_.Rps })
            Cpu    = Get-Median -Values ($sel | ForEach-Object { [double]$_.UsCpu })
            Rss    = Get-Median -Values ($sel | ForEach-Object { [double]$_.PeakRssMb })
            P50Spread = (& $spreadOf 'P50')
            P99Spread = (& $spreadOf 'P99')
            CpuSpread = (& $spreadOf 'UsCpu')
            Allocs = $(if ($allocVals.Count -gt 0) { Get-Median -Values $allocVals } else { $null })
            Ctx    = $(if ($ctxVals.Count -gt 0) { Get-Median -Values $ctxVals } else { $null })
            N      = $sel.Count
        }
    }
}

# The band is computed once, here, because two sections read it: the delta table and the cell
# factorial. A second computation would be a second definition of the same yardstick.
$calibrated = ($presentArms -contains 'aether') -and ($presentArms -contains 'aether_self')
$bandAll = @{}
foreach ($m in $metrics) {
    $bandAll[$m.Key] = @{}
    foreach ($conn in $conns) {
        $a = $stats["aether@$conn"]; $b = $stats["aether_self@$conn"]
        if ($null -eq $a -or $null -eq $b) { continue }
        $den = [double]$a[$m.Key]
        if ($den -gt 0) { $bandAll[$m.Key][$conn] = [math]::Abs(([double]$b[$m.Key] - $den) / $den) }
    }
}

Write-Host ''
Write-Host 'medians of usable reps (1.00 = equal to Aether at the same shape):'
Write-Host ("  {0,-12} {1,6} {2,6} {3,9} {4,9} {5,9} {6,9} {7,9} {8,9} {9,9}" -f
    'arm', 'conns', 'reps', 'rps', 'p50us', 'p99us', 'cpu/req', 'peak_MB', 'alloc/req', 'ctx/req')

foreach ($conn in $conns) {
    foreach ($name in $wantedArms) {
        $s = $stats["$name@$conn"]
        if ($null -eq $s) { continue }
        # n/a rather than 0.00 for an arm with no instrument: an empty column rendered as zero
        # would read as "this arm allocated nothing", which is the opposite claim.
        $allocText = $(if ($null -ne $s.Allocs) { "{0:0.00}" -f $s.Allocs } else { 'n/a' })
        $ctxText = $(if ($null -ne $s.Ctx) { "{0:0.000}" -f $s.Ctx } else { 'n/a' })
        Write-Host ("  {0,-12} {1,6} {2,6} {3,9} {4,9} {5,9} {6,9} {7,9} {8,9} {9,9}" -f
            $name, $conn, $s.N, ("{0:0.0}" -f $s.Rps), ("{0:0.0}" -f $s.P50),
            ("{0:0.0}" -f $s.P99), ("{0:0.0}" -f $s.Cpu), ("{0:0.0}" -f $s.Rss),
            $allocText, $ctxText)
    }
}

Write-Host ''
# The self arm is rotated like every other arm, so its distance from aether varies by rep. These
# timestamps are what show the pair sat close enough in time to be read as one machine state.
if ($presentArms -contains 'aether_self') {
    $gapText = @()
    foreach ($conn in $conns) {
        $gaps = @()
        foreach ($rep in 1..$Reps) {
            $a = @($rows | Where-Object { $_.Arm -eq 'aether' -and [int]$_.Connections -eq $conn -and [int]$_.Rep -eq $rep })
            $b = @($rows | Where-Object { $_.Arm -eq 'aether_self' -and [int]$_.Connections -eq $conn -and [int]$_.Rep -eq $rep })
            if ($a.Count -ne 1 -or $b.Count -ne 1) { continue }
            $ta = [datetime]::MinValue; $tb = [datetime]::MinValue
            if ([datetime]::TryParse($a[0].Utc, [ref]$ta) -and [datetime]::TryParse($b[0].Utc, [ref]$tb)) {
                $gaps += [math]::Abs(($tb - $ta).TotalSeconds)
            }
        }
        if ($gaps.Count -gt 0) {
            $gapText += ("c{0}: median {1:0}s max {2:0}s" -f $conn, (Get-Median -Values $gaps), (($gaps | Measure-Object -Maximum).Maximum))
        }
    }
    if ($gapText.Count -gt 0) {
        Write-Host ("self/aether pair gap, within each rep: {0}" -f ($gapText -join '; '))
    }
}

Write-Host ''
# The band is this checker's only yardstick, and it needs both aether and aether_self at the same
# shape. A round without them is still a valid measurement of every arm, but it carries no zero, and
# "no delta printed" must never read as "no difference measured": the deltas were never computed.
if (-not $calibrated) {
    $absent = (@('aether', 'aether_self') | Where-Object { $presentArms -notcontains $_ }) -join ' and '
    Write-Host ("UNCALIBRATED - this round has no {0} arm, so it carries no harness zero." -f $absent) -ForegroundColor Yellow
    Write-Host '  No delta was computed, and nothing here is a candidate. A table without deltas must'
    Write-Host '  not be read as "no difference measurable": re-run with -SelfArm before quoting any'
    Write-Host '  Aether-vs-competitor figure from this round.'
} else {
Write-Host 'harness zero (aether_self vs aether, same shape) and deltas that clear it:'
foreach ($m in $metrics) {
    $band = $bandAll[$m.Key]
    $bandText = ($conns | ForEach-Object {
            $v = $band[$_]
            if ($null -eq $v) { "c${_}=n/a" } else { "c$($_)=$('{0:0.00}' -f $v)x" }
        }) -join ' '
    Write-Host ("  {0,-8} self band: {1}" -f $m.Label, $bandText)

    # The header-cell and control arms are not competitors: their deltas are cells within one
    # binary, and they are read in the factorial section below against the same band. Comparing
    # them to aether here would print a second, differently-intended table for the same rows.
    foreach ($name in ($wantedArms | Where-Object { $_ -ne 'aether' -and $_ -ne 'aether_self' -and $controlArms -notcontains $_ })) {
        $deltas = @{}
        $signs = @{}
        $comparable = $true
        foreach ($conn in $conns) {
            $a = $stats["aether@$conn"]; $c = $stats["$name@$conn"]
            if ($null -eq $a -or $null -eq $c -or $null -eq $band[$conn]) { $comparable = $false; break }
            $den = [double]$a[$m.Key]
            if ($den -le 0) { $comparable = $false; break }
            $deltas[$conn] = ([double]$c[$m.Key] - $den) / $den
            $signs[$conn] = [math]::Sign($deltas[$conn])
        }
        if (-not $comparable) { continue }
        $clears = $true
        foreach ($conn in $conns) {
            if ([math]::Abs($deltas[$conn]) -le $band[$conn]) { $clears = $false }
        }
        $sameSign = (@($signs.Values | Select-Object -Unique).Count -eq 1)
        $text = ($conns | ForEach-Object { "c$($_)=$('{0:+0.00;-0.00}' -f $deltas[$_])x" }) -join ' '
        # The declared rule is a candidate in both shapes with the same sign. A directory holding one
        # shape cannot satisfy "both" however large its delta is - that is the shape of the declared
        # single-shape fallback block, not a defect in it.
        $verdict = $(if ($name -eq 'null') { 'floor arm - not a competitor' }
            elseif ($conns.Count -lt 2 -and $clears) { 'clears the band in one shape - a candidate needs both shapes' }
            elseif ($clears -and $sameSign) { 'CANDIDATE' }
            elseif ($clears -and -not $sameSign) { 'clears the band but changes sign - not a candidate' }
            else { 'no difference measurable in this round' })
        Write-Host ("    {0,-10} {1}   {2}" -f $name, $text, $verdict)
    }
}
}

# ---------------------------------------------------------------------------------------------
# The header cells, the instrument's controls and the context-switch indicator. Printed only when
# this round measured a cell arm: the certified five-arm round has none and reads as it always did.
# ---------------------------------------------------------------------------------------------
$cellPresent = @($wantedArms | Where-Object { $_ -ne 'aether_flat' -and $cellVariant.ContainsKey($_) })
if ($cellPresent.Count -gt 0) {
    Write-Host ''
    $cellShapes = @($conns | Where-Object {
        $c = $_
        -not ($null -eq $stats["aether_base@$c"] -or $null -eq $stats["aether_nid@$c"] -or
              $null -eq $stats["aether_nct@$c"] -or $null -eq $stats["aether_norm@$c"])
    })
    if ($cellShapes.Count -eq 0) {
        Write-Host 'header-cell effects: no shape has all four cells usable, so no effect can be formed' -ForegroundColor Yellow
        Write-Host '  (each is a subtraction between two cells at the same shape).' -ForegroundColor Yellow
    } elseif (-not $calibrated) {
        Write-Host 'header-cell effects: this round has no aether/aether_self pair, so an effect has no' -ForegroundColor Yellow
        Write-Host '  band to be read against, and none is printed.' -ForegroundColor Yellow
    } else {
        # The 2x2 the round was declared as: each header is an independent switch, so the two
        # single-header cells price each header and the interaction is what neither alone accounts
        # for. Values come from the counted binary only, so the instrument is on both sides of every
        # subtraction and cancels out of them.
        Write-Host 'header-cell effects within the counted binary (sign is left-hand minus right-hand):'
        foreach ($m in @(@{ Key = 'P50'; Label = 'p50'; Unit = 'us'; Fmt = '+0.0;-0.0' },
                         @{ Key = 'P99'; Label = 'p99'; Unit = 'us'; Fmt = '+0.0;-0.0' },
                         @{ Key = 'Cpu'; Label = 'cpu/req'; Unit = 'us/req'; Fmt = '+0.00;-0.00' })) {
            Write-Host ("  {0}:" -f $m.Label)
            $fmt = '{0:' + $m.Fmt + '}'
            $defs = @(
                @{ Name = 'id'; Formula = 'nid - base'; Terms = 2; Inputs = @('nid', 'base'); Value = { param($b, $i, $c, $n) $i - $b } },
                @{ Name = 'charset'; Formula = 'nct - base'; Terms = 2; Inputs = @('nct', 'base'); Value = { param($b, $i, $c, $n) $c - $b } },
                @{ Name = 'bundle'; Formula = 'norm - base'; Terms = 2; Inputs = @('norm', 'base'); Value = { param($b, $i, $c, $n) $n - $b } },
                @{ Name = 'interaction'; Formula = 'norm - nid - nct + base'; Terms = 4; Inputs = @('norm', 'nid', 'nct', 'base'); Value = { param($b, $i, $c, $n) $n - $i - $c + $b } }
            )
            foreach ($d in $defs) {
                $parts = @()
                $notes = @()
                foreach ($conn in $cellShapes) {
                    $b = [double]$stats["aether_base@$conn"][$m.Key]
                    $i = [double]$stats["aether_nid@$conn"][$m.Key]
                    $c = [double]$stats["aether_nct@$conn"][$m.Key]
                    $n = [double]$stats["aether_norm@$conn"][$m.Key]
                    $effect = & $d.Value $b $i $c $n
                    $ratio = $(if ($b -gt 0) { '{0:+0.0%;-0.0%}' -f ($effect / $b) } else { 'n/a' })
                    $parts += ("c{0}={1}{2} ({3})" -f $conn, ($fmt -f $effect), $m.Unit, $ratio)
                    $bandFrac = $bandAll[$m.Key][$conn]
                    if ($null -eq $bandFrac) { $notes += "c${conn}=n/a"; continue }
                    # An effect is the difference of two medians; the interaction is a sum of four, so
                    # its own noise is sqrt(2) times that difference's. Read against the two-median
                    # band, a four-term contrast calls its noise a finding, and the pilot of
                    # 2026-11-14 did exactly that: three of its four inputs sat inside the band and
                    # the interaction still printed "resolved".
                    $bandYard = $bandFrac * $b * [math]::Sqrt($d.Terms / 2.0)
                    # The band is a proxy for noise, and with five reps it can collapse: the rehearsal
                    # of 2026-11-14 measured aether 800 us against aether_self 802 us and called a
                    # +101 us difference from *removing* a header "resolved", while the base arm's own
                    # reps ranged over 394 us. So an effect must also clear the scatter of its own
                    # inputs; when the proxy is narrower than the measured scatter, the scatter wins.
                    $spreadYard = 0.0
                    foreach ($armName in @($d.Inputs | ForEach-Object { "aether_$_@$conn" })) {
                        $sv = $stats[$armName]["$($m.Key)Spread"]
                        if ($null -ne $sv -and [double]$sv -gt $spreadYard) { $spreadYard = [double]$sv }
                    }
                    $yardstick = [math]::Max($bandYard, $spreadYard)
                    $notes += $(if ([math]::Abs($effect) -gt $yardstick) { "c${conn}=resolved" }
                        else { "c${conn}=not resolved" })
                }
                Write-Host ("    {0,-12} {1,-24} {2,-3} {3}" -f $d.Name, ($d.Formula), '', (@($parts) -join '  '))
                Write-Host ("    {0,-12} {1}" -f '', (@($notes) -join '  '))
            }
        }
        Write-Host '  "not resolved" means the effect did not clear its yardstick at that shape. The yardstick'
        Write-Host '  is the larger of the aether/aether_self band (times sqrt(2) for the four-term interaction)'
        Write-Host '  and the range of that effect''s own input arms across the round''s reps: a band built from'
        Write-Host '  two medians can collapse to a few microseconds by chance, and the reps'' scatter is then'
        Write-Host '  the only honest measure of what the round can resolve.'

        Write-Host '  A resolved effect prices that header; it is not an explanation of the p50 gap.'
    }
}

# Allocations. The declared prediction is the one this experiment exists to test: the two headers
# change which bytes are written, not how many allocations the path makes. The only yardstick that
# does not pretend to be a statistical test is the spread of the reps inside one cell.
$allocPresent = @($wantedArms | Where-Object { $allocArms -contains $_ })
if ($allocPresent.Count -gt 0) {
    Write-Host ''
    Write-Host 'allocations per request (the allocator''s own count over the generator''s completed count):'
    foreach ($conn in $conns) {
        $bits = @()
        foreach ($name in @('aether_base', 'aether_nid', 'aether_nct', 'aether_norm', 'aether_flat', 'aether')) {
            if ($wantedArms -notcontains $name) { continue }
            $s = $stats["$name@$conn"]
            if ($null -eq $s) { $bits += ("{0}=n/a" -f $name); continue }
            if ($null -eq $s.Allocs) {
                # Two different absences: the counter-off control is a build that deliberately has no
                # counter, the shipped arm was never instrumented at all.
                $bits += ("{0}={1}" -f $name, $(if ($name -eq 'aether_flat') { 'counter off' } else { 'no instrument' }))
                continue
            }
            $vals = @($rows | Where-Object { $_.Arm -eq $name -and [int]$_.Connections -eq $conn -and
                    $_.Usable -eq 'True' -and "$($_.AllocsPerReq)" -ne '' } |
                ForEach-Object { [double]$_.AllocsPerReq })
            $spread = $(if ($vals.Count -gt 1) {
                    ($vals | Measure-Object -Maximum).Maximum - ($vals | Measure-Object -Minimum).Minimum
                } else { 0.0 })
            $bits += ("{0}={1:0.00} (spread {2:0.00})" -f $name, [double]$s.Allocs, $spread)
        }
        Write-Host ("  c{0}: {1}" -f $conn, ($bits -join '  '))
    }
    Write-Host '  The four cells must agree: a cell-to-cell difference larger than the spread of the reps'
    Write-Host '  inside one cell is a finding, one inside that spread is not. The counters are integers,'
    Write-Host '  so the ratio''s resolution is around 0.001 per request.'
}

# The controls. Both are subtractions between programs, not between headers, and they are what
# separates the instrument's cost from the thing it was installed to measure.
if (@($controlArms | Where-Object { $wantedArms -contains $_ }).Count -gt 0) {
    Write-Host ''
    Write-Host 'controls (a subtraction between two programs, not a header effect):'
    foreach ($conn in $conns) {
        $a = $stats["aether@$conn"]; $f = $stats["aether_flat@$conn"]; $b = $stats["aether_base@$conn"]
        if ($null -eq $a) { continue }
        $bits = @()
        if ($null -ne $f) {
            $bits += ("rebuild flat-aether: p50 {0:+0.0;-0.0}us, cpu/req {1:+0.00;-0.00}us" -f
                ($f.P50 - $a.P50), ($f.Cpu - $a.Cpu))
        } else { $bits += 'rebuild: aether_flat not measured' }
        if ($null -ne $f -and $null -ne $b) {
            $allocDelta = $(if ($null -ne $b.Allocs -and $null -ne $f.Allocs) {
                    '{0:+0.00;-0.00}/req' -f ($b.Allocs - $f.Allocs)
                } else { 'n/a' })
            $bits += ("counter base-flat: p50 {0:+0.0;-0.0}us, alloc {1}" -f ($b.P50 - $f.P50), $allocDelta)
        } else { $bits += 'counter: needs aether_base and aether_flat' }
        Write-Host ("  c{0}: {1}" -f $conn, ($bits -join ';  '))
    }
    Write-Host '  A cell effect no larger than these is not a header effect, and this round does not'
    Write-Host '  separate them. The rebuild term also covers the cell arm''s own source difference from'
    Write-Host '  the shipped arm, so it bounds a plain rebuild rather than isolating codegen.'
}

# Context switches: measured, printed, and explicitly not a verdict. The counter sums this
# process' thread switches; it cannot tell an IOCP completion delivered on another thread from
# idle-thread or scheduler switching, so a relation to the gap is a hypothesis to trace, not a cause.
if ($hasCtx) {
    Write-Host ''
    $ctxRows = @($rows | Where-Object { "$($_.CtxSwitchPerReq)" -ne '' })
    if ($ctxRows.Count -eq 0) {
        Write-Host 'context switches: the per-process counter returned nothing in this round, so the' -ForegroundColor Yellow
        Write-Host '  column is empty and no relation can be read from it.' -ForegroundColor Yellow
    } else {
        Write-Host 'context switches per completed request (a supporting indicator, never a cause):'
        foreach ($conn in $conns) {
            $bits = @()
            foreach ($name in $wantedArms) {
                $s = $stats["$name@$conn"]
                if ($null -eq $s) { continue }
                if ($null -eq $s.Ctx) { $bits += ("{0}=n/a" -f $name); continue }
                $bits += ("{0}={1:0.000}" -f $name, $s.Ctx)
            }
            if ($bits.Count -gt 0) { Write-Host ("  c{0}: {1}" -f $conn, ($bits -join '  ')) }
        }
        Write-Host '  This is the server process'' own thread switching across the rep: a lower bound, since'
        Write-Host '  threads that exit lose their counts. A stable relation to the p50 gap would justify an'
        Write-Host '  independent trace of which thread completes an operation; the column alone does not.'
    }
}

Write-Host ''
if ($calibrated) {
    Write-Host 'The band is an advisory yardstick, not a statistical test. A candidate only slightly above'
    Write-Host 'it needs more reps before it can be called a difference. The fixed round says nothing'
    Write-Host 'about throughput; only a later ceiling round ranks delivery.'
} else {
    Write-Host 'The fixed round says nothing about throughput; only a later ceiling round ranks delivery.'
}
exit 0