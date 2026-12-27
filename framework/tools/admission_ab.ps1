#Requires -Version 5.1
<#
.SYNOPSIS
    Measures what the bounded admission walk costs on the real serve path: ADMISSION_SCAN_WINDOW =
    32 against an unbounded window, two builds of one tree, one load, rotated arms.

.DESCRIPTION
    PROB-0037 is the open trade-off around the bounded walk in `pump`: the simulator measures what
    it costs in tail latency (p99 roughly doubles in every scenario with the queue bound at 64) but
    cannot price what it buys (bounded policy work per pump), and the serve path was never measured.
    The criteria were declared before any change: CONFIRM if an owner-run A/B on the real serve path
    shows the latency reduction exceeds the noise floor while the pump-cost difference is
    measurable and smaller; REFUTE if the gain does not reproduce off-simulator, or the cost is
    unmeasurable or larger. This script is the experiment those criteria were waiting for. It
    prints the inputs; the ruling stays the owner's.

    The setup, and why each guard exists:
      * The framework workspace is copied twice under -ExportDir, excluding build output. The
        second copy's `ADMISSION_SCAN_WINDOW` is replaced with `usize::MAX / 2` (examine the whole
        queue). The declaration must appear exactly once and must currently say -Window; a moved or
        renamed constant stops the run instead of quietly producing two identical binaries.
      * Every file in both copies is hashed after the patch and before any build. The trees must
        differ in exactly that one path - an export that differs anywhere else is not a controlled
        A/B, whatever it measures.
      * The two built binaries must have different SHA-256s, and the second arm's own /sched-stats
        answer must name exactly `usize::MAX / 2` while the first names 32. A hash is an identity,
        not a behaviour: the JSON is what proves the patched constant reached the running code,
        and a finite window wider than the run's peak queue is not accepted in its place.

    One arm, one rep is `load_arm.ps1`'s job: port free, banner identity, generator run, CPU and
    RSS around it, then one probe of /sched-stats and the stop. The probe is read after the
    counters, so the probe request cannot enter cpu/req.

    Why the load is a tail shape (`/tail`, not `/ping`): a queue deeper than the window needs more
    work waiting than the window bounds, and the open-loop generator keeps one request in flight
    per connection and refuses a run that answers less than 99% of its schedule or whose median
    send lag exceeds one per-connection slot. Pacing it above the handler capacity builds a queue
    and gets the rep rejected as NOT-DELIVERED; pacing it below
    leaves the queue near zero (a `/ping` self-run recorded no scan-window halt at all). The serve
    example's `/tail` route stalls every handler that starts inside a short periodic window, so the
    schedule stays deliverable between windows and each window fills the queue past the bound. A
    tail is also the shape the window is supposed to protect against: the cost it removes is the
    wait of the requests behind a slow one.

    What the window can change on this path, stated so the result is read for what it is: handler
    jobs are one FIFO class, so the admission order itself is arrival order either way. The bounded
    walk starts at a rotating cursor position and examines at most the window; the unbounded walk
    examines the whole order from cursor 0. On a queue deeper than the window that is a different
    set of jobs admitted per pump, and a different amount of policy work; on a shallow queue the
    two are identical and the only honest reading is that the regime was not reached.

    The work side is counted by the engine, not sampled: every position the walk examines that has
    a live job behind it makes one `try_admit`; a refusal is counted in `skipped_unfit`, an
    admission in `admitted`. (skipped_unfit + admitted) / admitted is therefore admission attempts
    per admitted request. A stale entry - the order snapshot names a job that is already gone - is
    examined without an attempt and counted in neither, so this is attempts, not examinations: a
    lower bound on the walk's length, and exactly the work the constant bounds. The cpu/req column
    is the same cost sampled in time, and on a co-located generator it is the noisier of the two.
    The count is exact inside one rep but not across two: the queue depth and the arrival phase
    differ from run to run, so read it against the -Self work column exactly as the percentiles are
    read against theirs. Both are printed; neither is a ruling.

    The cost of that rotation is a turn, and a turn is only worth something when the queued work
    differs in cost. With the stall alone every queued request costs the same once it starts, so
    admitting a different set of them is a permutation of identical jobs: the first run of this
    shape measured exactly that, a null inside the same-binary floor on every rep. `-HeavyMs` adds a
    heavier class to the mix: `/tail?slow=1` holds its slot for that many milliseconds whenever it
    runs, and the generator is handed a repeated `--url` list with one `?slow=1` in every
    `-HeavyEvery`, so the cost belongs to the request and not to a phase of a wall clock. That
    distinction is the experiment. A cost assigned by start time holds every job queued at one
    instant equally, so the queue still holds a single cost and a rotated admission order is still
    a permutation of identical work; worse, the same request would then cost differently in the two
    arms, and the schedule itself, not only its order, would depend on the scheduler under test.
    With the class in the URL both arms are offered the same work in the same order and admission
    order is the only variable left. The hold is `max` against any stall in effect, so a heavy
    request that starts inside a stall window still wakes with that window. `/sched-stats` reports
    how many heavy requests each arm served; the arm summary prints it, and per-rep gates refuse a
    rep whose served heavies miss the number the schedule carried (the rotation is the client's
    own, so a miss means the generator was not handed that mix) or whose two arms served materially
    different heavy loads — otherwise the delta would price that difference instead of the window.
    `-HeavyMs 0` (the default) is the delivered shape and is still the right control: with it the
    tool should print a null, and a delta there means something other than the admitted set is
    moving.

    Regime gate, in both directions:
      * `scan_window_halts` counts walks that ended at the window bound with jobs unexamined. If a
        bounded rep records none, the queue never reached the window in that rep and its percentiles
        answer nothing, however different they look. The bar is per rep, not on the median: one rep
        that reached the regime does not lend its regime to another. The run is refused (exit 1),
        not summarised.
      * The counter is lifetime and connection admission pumps the same queue, so a lone halt says
        only that some walk somewhere was truncated. The same gate therefore requires the rep's own
        `peak_queue` to be above the window: that is the queue which carried work, and a halt it did
        not produce belongs to connection setup rather than to the load.
      * If the unbounded arm records any halt, the binary that answered was still bounded - the
        patch did not take effect. That is a setup failure (exit 2), never a result.

    `-Self` builds one tree once and runs that binary as both arms. Whatever delta it prints is
    this harness's noise floor, and every step except the patch and the second build runs. It is
    also the cheapest way to prove the tool's mechanics before spending two release builds. A floor
    is a spread across pairs, so `-Self` with fewer than two reps is refused; and in `-Self` every
    usable rep must have a usable counterpart rep in the other arm, because the pair tables compare
    rep n with rep n and a rep that dropped out of them would leave the floor computed over an
    undeclared subset. The two-build A/B keeps the declared bar instead (more than one rejected rep
    per arm re-runs the block whole), because its tables are per arm and a pair is not consumed.

.PARAMETER Reps
    Repeats per arm. One rep is an anecdote; the spread across reps is the error bar. `-Self` needs
    at least two, because its floor is a spread across pairs and one pair has none.

.PARAMETER Rate / Duration / Connections
    The offered load, identical for both arms. Windows caps rate / connections at 500/s (the
    generator's 1 ms timer floor); Test-LoadShape refuses anything above it. The connections count
    also caps how deep the queue can ever be — one request in flight per connection — so it must
    exceed the window by more than the handler slots, or the regime is unreachable whatever else is
    tuned. The generator divides the requests it completed by wall time, and wall time carries
    connection setup plus the drain after the last scheduled send; that fixed slice is what the 99%
    delivery bar has to absorb, so a duration short enough to spend most of the bar on it leaves no
    room for a rep's own queue. Ten seconds is the default for that reason, not to collect more
    samples.

.PARAMETER Path / Expect
    The route under load and the exact body it must answer. The default is the serve example's
    tail route; `/ping` never reaches the window at a rate the generator will deliver.

.PARAMETER StallMs / StallPeriodMs
    The tail: every handler that starts inside a freeze of StallMs is held until the window ends,
    and a new window starts every StallPeriodMs. Both arms get the same values through
    AETHER_SCHED_STALL_MS / AETHER_SCHED_STALL_PERIOD_MS and they are recorded in setup.txt. The
    stall must be shorter than one generator slot (Connections / Rate) or a stalled connection
    falls behind its own schedule and the rep is rejected. The defaults satisfy every precondition
    by arithmetic alone, with room: 128 - 8 = 120 connections beyond the slots against a 32-job
    window, 1200/s x 40 ms = 48 arrivals per stall against 40 jobs to clear it (the 32-job window
    plus the 8 slots), and 40 ms inside a 106.7 ms generator slot. They also keep the server clear
    of its capacity edge: a shape paced at the handler ceiling fills the queue with work the server
    cannot answer in time, the generator rejects those reps for delivery, and the arms being
    compared are then a saturation experiment rather than a window one.

.PARAMETER HeavyMs / HeavyEvery
    The heavy class: `/tail?slow=1` holds its handler slot for HeavyMs, at max against any stall
    already in effect. The generator is handed HeavyEvery URLs per cycle and one of them is the slow
    one, so one request in HeavyEvery is heavy and the mix is part of the schedule both arms are
    served. It is deliberately not a duty cycle on a wall clock: classifying by start instant would
    give every job queued at one instant the same cost, leaving the queue a single cost to permute,
    and would make the same request cost differently in the two arms. HeavyMs 0 disables the class
    and is the default, because the stall-only shape is the control. The hold must stay under one
    generator slot (Connections / Rate) for the same delivery reason the stall does, HeavyEvery must
    be at least 4 so the heavy class stays a minority, and the schedule must carry at least 200
    heavy requests or the class is a handful of outliers measured as a percentile. The per-rep gates
    below check the served count against the scheduled one and across arms.

.PARAMETER Slots
    Handler slots the scheduler admits at once (AETHER_SCHED_SLOTS for both arms). Read it with the
    stall window: the queue can only pass the 32-job bound when more requests are waiting than both
    the slots and the window, and the stall is what fills it.

.PARAMETER Window
    The value the tree must currently declare, and the bound the regime gate tests against. Read
    from the source before the copy: a -Window that disagrees with the tree is refused.

.PARAMETER ExportDir
    Parent directory for the two exported trees, outside the repository per the isolation rule
    (the default keeps the harnesses' usual scratch root). A re-run needs a different -ExportDir or
    the old trees removed by the owner; this script never deletes them.

.PARAMETER Self
    Noise floor: one tree, one build, the same binary as both arms. Nothing is patched.

.PARAMETER CheckShape
    Runs the guards that are facts about the shape alone and stops after the last of them, before the
    machine is read (port, previous run directory, exported trees) and before anything is built or
    loaded. Each run prints the modelled occupancy that admitted or refused it; a refused shape exits
    2 with the same message a real run would print. The fixture suite in `tools/tests` drives this
    seam, so the bars are pinned without needing a load generator, a server or a build.

.NOTES
    A script file needs an execution policy that permits it. Run it the way the other tools here are
    run:
      powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Self -Reps 3
    Two release builds of the workspace (lto = "fat", codegen-units = 1) are part of the cost.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Self -Reps 3
    # noise floor at the A/B's own shape: whatever delta prints here is the harness's own.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Reps 5 -ExportDir C:\tmp\admission-ab-1 -OutDir framework\target\admission-ab-2026-11-09
    # the default shape (1200/s, 128 connections, 8 slots, a 40 ms tail every 500 ms for 10 s),
    # five reps per arm. This is the stall-only control and should print a null.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -Self -Reps 3 -HeavyMs 30 -HeavyEvery 20
    # the heavy shape's own floor: one request in twenty is /tail?slow=1 and holds its slot for 30 ms,
    # with the stall unchanged. One in ten at these defaults models an occupancy of 0.73, above the
    # bar; one in twenty models 0.51 and keeps the stall-only queue depth. Run the floor before the
    # two-build A/B at this shape.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\admission_ab.ps1 -CheckShape -HeavyMs 30 -HeavyEvery 20
    # print the modelled occupancy for a shape and stop, without a load generator or a build. Exit 0
    # means every pre-build guard accepts it; the fixture suite runs the refused shapes this way.
#>
[CmdletBinding()]
param(
    [int]$Reps = 5,
    [double]$Rate = 1200,
    [int]$Duration = 10,
    [int]$Connections = 128,
    [int]$Port = 3317,
    [int]$Slots = 8,
    [int]$Workers = 8,
    [string]$Path = '/tail',
    [string]$Expect = 'tail',
    [int]$StallMs = 40,
    [int]$StallPeriodMs = 500,
    [int]$HeavyMs = 0,
    [int]$HeavyEvery = 10,
    [int]$Window = 32,
    [string]$OutDir = '',
    [string]$ExportDir = 'C:\tmp\admission-ab',
    [string]$Loadgen = '',
    [switch]$Self,
    [switch]$CheckShape
)

$ErrorActionPreference = 'Stop'

# The arm-identity rules live in one file, shared with every other harness here.
. (Join-Path $PSScriptRoot 'load_arm.ps1')

$FrameworkDir = Split-Path -Parent $PSScriptRoot
if (-not $Loadgen) { $Loadgen = Join-Path $FrameworkDir 'target\release\examples\openloop_loadgen.exe' }
if (-not $OutDir) {
    $OutDir = Join-Path $FrameworkDir $(if ($Self) { 'target\admission-ab-self' } else { 'target\admission-ab' })
}

# -CheckShape stops after the last pre-build guard, so the guards are what it exercises and nothing
# else: no load generator, no export, no two release builds. It is the seam the fixture suite drives.
if (-not $CheckShape -and -not (Test-Path $Loadgen)) {
    Write-Host ("the load generator is missing: {0}" -f $Loadgen) -ForegroundColor Red
    Write-Host '  cargo build --release -p aether-tests --example openloop_loadgen'
    exit 2
}
if (-not (Test-LoadShape -Rate $Rate -Connections $Connections)) { exit 2 }
if ($Reps -lt 1) {
    Write-Host ("-Reps {0} runs no arm" -f $Reps) -ForegroundColor Red
    exit 2
}
# A floor is the spread of the same comparison across pairs. One pair prints one number and no
# spread, so a -Self run with one rep would offer a "floor" that is a single delta.
if ($Self -and $Reps -lt 2) {
    Write-Host ("-Self with -Reps {0} prints one pair, and one pair has no spread to be a floor" -f $Reps) -ForegroundColor Red
    Write-Host '  use -Reps 2 or more'
    exit 2
}
# A queue can never hold more than one request per connection less the running handlers. If that
# ceiling is not above the window, no stall size can make the walk truncate, so the shape is
# refused before two release builds are spent on it.
if ($Connections - $Slots -le $Window) {
    Write-Host ("{0} connections and {1} handler slots cap the queue at {2}, not above the {3}-job window" -f
        $Connections, $Slots, ($Connections - $Slots), $Window) -ForegroundColor Red
    Write-Host '  raise -Connections (one in-flight request per connection) or lower -Slots; without a'
    Write-Host '  queue deeper than the window, the two arms cannot differ in admission order'
    exit 2
}
# A stall longer than one generator slot makes the stalled connection miss its next scheduled
# send, which the generator rejects the rep for. This is a precondition on the shape, not a result.
$workerSlotMs = $Connections * 1000.0 / $Rate
if ($StallMs -gt 0 -and $StallPeriodMs -gt $StallMs -and $StallMs -ge $workerSlotMs) {
    Write-Host ("a {0}ms stall is longer than the generator's {1:0.0}ms per-connection slot at {2}/s over {3} connections" -f
        $StallMs, $workerSlotMs, $Rate, $Connections) -ForegroundColor Red
    Write-Host '  the stalled worker would miss its next send and the rep would be rejected as NOT-DELIVERED'
    Write-Host '  shorten -StallMs, raise -Connections, or lower -Rate'
    exit 2
}
if ($StallMs -lt 0 -or $StallPeriodMs -le 0 -or $StallMs -ge $StallPeriodMs -and $StallMs -ne 0) {
    Write-Host ("stall shape must be 0 <= -StallMs < -StallPeriodMs, got {0}ms every {1}ms" -f $StallMs, $StallPeriodMs) -ForegroundColor Red
    exit 2
}
# The heavy class is a hold too, so it carries the same per-connection hazard: a handler that holds
# longer than one generator slot makes its connection miss the next send. The stall guard above
# covers the stall; this one covers the case where the heavy hold is the longer of the two.
if ($HeavyMs -lt 0) {
    Write-Host ("heavy shape must be -HeavyMs >= 0, got {0}" -f $HeavyMs) -ForegroundColor Red
    exit 2
}
# One heavy in every HeavyEvery means HeavyEvery - 1 of them are light, and the light ones are what
# the window can move forward in a heavy one's place. At 3 or less the "mix" is half heavy or more,
# the queue has almost no light work to rotate, and the shape stops being one the window could
# reorder to advantage.
if ($HeavyMs -gt 0 -and $HeavyEvery -lt 4) {
    Write-Host ("-HeavyEvery {0} makes one request in {0} heavy, too dense for a mix: use 4 or more" -f $HeavyEvery) -ForegroundColor Red
    exit 2
}
if ($HeavyMs -gt 0 -and $HeavyMs -ge $workerSlotMs) {
    Write-Host ("a {0}ms heavy hold is not shorter than the generator's {1:0.0}ms per-connection slot at {2}/s over {3} connections" -f
        $HeavyMs, $workerSlotMs, $Rate, $Connections) -ForegroundColor Red
    Write-Host '  a heavy connection would miss its next send and the rep would be rejected as NOT-DELIVERED'
    Write-Host '  shorten -HeavyMs, raise -Connections, or lower -Rate'
    exit 2
}
# Mean occupancy, so a shape that is deliverable per window is also deliverable over the rep. Every
# request holds its slot for the handler's own service time; one that starts inside a stall window is
# held for half that window longer on average; a heavy one is held for max(remaining stall, HeavyMs),
# and one request in HeavyEvery is heavy. Above the bar the queue is saturated across the rep, the
# generator rejects it for delivery, and the two arms would be a saturation experiment whatever the
# window does. The walk's own per-pump work (PROB-0038a) is still left out, so the figure still
# understates the real occupancy. The handler term was missing until 2026-11-09: the model printed
# 0.60 for 3000/s on 2 slots with a 20ms stall every 500ms and let that shape through, and one rep of
# four then lost delivery to a saturated queue (PROB-0038); with the term that shape models 1.07.
# $handlerMs is measured, not assumed: at 2000/s over 128 connections and 8 slots with the stall off
# the queue stayed at depth 1 with 0 window halts, so nothing queued ahead of a request and its
# service time is bracketed by the server's 213-272us of CPU per request below and the client's
# 328-401us p50 (which also carries the round trip) above; 0.31 sits between them (2026-11-09,
# admission-diag-service).
# The bar was 0.8 until 2026-11-09, when a pilot at 0.685 by the old model (1200/s, a 30ms heavy one
# in ten; 0.73 with the handler term) lost delivery on one unbounded rep; 0.6 keeps a 1.67x capacity
# margin over the model, and any shape above it is refused until one at 0.6 has been observed to
# deliver.
$handlerMs = 0.31
# One constant, three readers: the comparison, the printed line and setup.txt. As three literals they
# could disagree, and a bar printed as 0.60 while compared at 0.65 would leave the fixture suite
# green - cases at 0.51 and 0.73 straddle that whole window. The suite therefore also holds a shape
# at 0.62, which is what makes the bar itself, not just its neighbourhood, a pinned value.
$occupancyBar = 0.6
$stallMeanMs = if ($StallMs -gt 0) {
    [double]$StallMs * [double]$StallMs / (2.0 * [double]$StallPeriodMs)
} else { 0.0 }
$meanHoldMs = $handlerMs + $stallMeanMs
if ($HeavyMs -gt 0) {
    # E[max(S, H)] over a stall remainder S uniform on [0, StallMs]: the heavy hold when it is the
    # longer of the two, and (StallMs^2 + HeavyMs^2) / (2 * StallMs) when it is not.
    $heavyMeanMs = if ($HeavyMs -ge $StallMs) {
        [double]$HeavyMs
    } else {
        ([double]$StallMs * [double]$StallMs + [double]$HeavyMs * [double]$HeavyMs) / (2.0 * [double]$StallMs)
    }
    $meanHoldMs = $handlerMs + $stallMeanMs + ($heavyMeanMs - $stallMeanMs) / [double]$HeavyEvery
}
$occupancy = $Rate * $meanHoldMs / 1000.0 / [double]$Slots
if ($occupancy -gt $occupancyBar) {
    Write-Host ("this shape holds a slot {0:0.00} of the time on average ({1:0.00}ms per request over {2} slots at {3}/s)" -f
        $occupancy, $meanHoldMs, $Slots, $Rate) -ForegroundColor Red
    Write-Host '  at that occupancy the rep is a saturation experiment, not a window one, and the generator'
    Write-Host '  will reject it for delivery; shorten -StallMs/-HeavyMs, raise -HeavyEvery, or lower -Rate'
    exit 2
}
# The same figures reach every run's evidence, not only the refusal: an admitted shape records the
# model that admitted it, so "why did this shape pass" is read from its setup.txt instead of being
# re-derived from the literals above after the constants or the bar change.
$occupancyLine = "modelled occupancy {0:0.00} ({1:0.00}ms per request over {2} slots at {3}/s, bar {4:0.00}, handler {5:0.00}ms)" -f
    $occupancy, $meanHoldMs, $Slots, $Rate, $occupancyBar, $handlerMs

# The request mix the generator is handed: HeavyEvery - 1 light paths then the slow one, so global
# slot k sends path k % HeavyEvery and the heavy class lands on a fixed phase of the schedule both
# arms receive. One URL is one share of the schedule; the mix is the client's, not the server's, so
# the two arms are offered identical work in identical order and only the admission order varies.
if ($HeavyMs -gt 0 -and $Path -match '\?') {
    Write-Host ("-Path '{0}' already carries a query, so this tool cannot add ?slow=1 to it" -f $Path) -ForegroundColor Red
    Write-Host '  the heavy class is selected by the request URL; give -Path a query-less route'
    exit 2
}
$urls = @($Path)
$expectedHeavy = 0
if ($HeavyMs -gt 0) {
    # The schedule carries floor(rate x duration / HeavyEvery) requests on the slow path, and that
    # count is what the served counter is checked against per rep. Below a couple of hundred the
    # class is a handful of outliers being read as a percentile.
    $expectedHeavy = [int][math]::Floor($Rate * $Duration / [double]$HeavyEvery)
    if ($expectedHeavy -lt 200) {
        Write-Host ("this schedule carries {0} heavy requests at {1}/s for {2}s with one in {3} - too few to read" -f
            $expectedHeavy, $Rate, $Duration, $HeavyEvery) -ForegroundColor Red
        Write-Host '  raise -Rate or -Duration, or lower -HeavyEvery, so the class is measurable rather than incidental'
        exit 2
    }
    # Exactly HeavyEvery entries per cycle. The default $urls above is not an extra light share: it
    # is the first of the HeavyEvery - 1 light ones, so it is rebuilt rather than appended to. An
    # appended list made the cycle HeavyEvery + 1 (1-in-21 for -HeavyEvery 20) and served 571
    # heavies of 600 on 2026-11-09, inside the gate's old 5% band.
    $urls = @()
    for ($i = 0; $i -lt $HeavyEvery - 1; $i++) { $urls += $Path }
    $urls += ("{0}?slow=1" -f $Path)
    if ($urls.Count -ne $HeavyEvery) {
        Write-Host ("the URL cycle has {0} entries, not {1} - the mix is not one in {2}" -f
            $urls.Count, $HeavyEvery, $HeavyEvery) -ForegroundColor Red
        exit 2
    }
}
# Requests keep arriving while both slots are stalled, so one window must collect more than the
# window plus the slots for the queue to pass the bound. Below that the regime is arithmetic that
# cannot happen, and the refusal costs nothing compared with two release builds.
if ($StallMs -gt 0) {
    $arrivalsInWindow = $Rate * $StallMs / 1000.0
    if ($arrivalsInWindow -le $Window + $Slots) {
        Write-Host ("a {0}ms stall collects {1:0.0} requests at {2}/s, not more than the {3} window + {4} slots" -f
            $StallMs, $arrivalsInWindow, $Rate, $Window, $Slots) -ForegroundColor Red
        Write-Host '  the queue could not pass the window; raise -StallMs or -Rate (within the per-connection floor)'
        exit 2
    }
}
# -CheckShape stops here: every guard above is a fact about the shape alone, and the ones below read
# the machine (port, previous run, exported trees). The fixture suite drives this seam, so a bar that
# stops biting fails a case instead of passing silently.
if ($CheckShape) {
    Write-Host $occupancyLine
    Write-Host 'shape accepted by every shape guard (-CheckShape stopped before any build)'
    exit 0
}
# A port already answering means the first arm would measure a stranger. Checked here, before two
# release builds: the per-rep guard inside Invoke-LoadArm only fires after the builds.
if (-not (Test-PortFree -Port $Port)) {
    Write-Host ("port {0} is already answering - stop whatever holds it, or pass another -Port" -f $Port) -ForegroundColor Red
    exit 2
}
# A directory that already holds rows.csv already describes a run. Refusing a stale directory is
# the same rule the comparison driver follows: a run directory describes exactly one round.
if (Test-Path (Join-Path $OutDir 'rows.csv')) {
    Write-Host ("{0} already holds rows.csv from an earlier run" -f $OutDir) -ForegroundColor Red
    Write-Host '  use a fresh -OutDir; a re-run is a separately labelled directory'
    exit 2
}

# The constant is read from the tree that will be copied, before the copy: the patch target and the
# regime gate must both be facts about this source, not about a number typed twice.
$engineRel = 'scheduler\src\engine.rs'
$engineSrc = Join-Path $FrameworkDir $engineRel
if (-not (Test-Path $engineSrc)) {
    Write-Host ("{0} is missing - the workspace is not where this script expects it" -f $engineSrc) -ForegroundColor Red
    exit 2
}
$declaration = 'pub const ADMISSION_SCAN_WINDOW: usize = (\d+);'
$found = [regex]::Matches([IO.File]::ReadAllText($engineSrc), $declaration)
if ($found.Count -ne 1) {
    Write-Host ("the declaration '{0}' appears {1} time(s) in {2}" -f $declaration, $found.Count, $engineRel) -ForegroundColor Red
    Write-Host '  the patch would be ambiguous or miss its target; refusing to build an uncontrolled A/B'
    exit 2
}
$declaredWindow = [int]$found[0].Groups[1].Value
if ($declaredWindow -ne $Window) {
    Write-Host ("the tree declares ADMISSION_SCAN_WINDOW = {0}; -Window says {1}" -f $declaredWindow, $Window) -ForegroundColor Red
    Write-Host '  the regime gate would test a bound the binary does not have; refusing'
    exit 2
}

# Accumulate instead of returning an array from an if-expression: PowerShell unrolls a one-element
# array on the way out, so the -Self list would arrive as a bare hashtable and $trees[0] would be
# empty.
$trees = @()
if ($Self) {
    $trees += @{ Label = 'self'; Path = (Join-Path $ExportDir 'self') }
} else {
    $trees += @{ Label = 'bounded'; Path = (Join-Path $ExportDir 'bounded') }
    $trees += @{ Label = 'unbounded'; Path = (Join-Path $ExportDir 'unbounded') }
}
foreach ($t in $trees) {
    if (Test-Path $t.Path) {
        Write-Host ("{0} already exists - exported trees are never overwritten" -f $t.Path) -ForegroundColor Red
        Write-Host '  pass a fresh -ExportDir, or remove the old trees yourself'
        exit 2
    }
}
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null

Write-Host ("admission-ab: {0}" -f $(if ($Self) { 'noise floor (one tree, one build, both arms the same binary)' } else { 'ADMISSION_SCAN_WINDOW 32 vs usize::MAX / 2' }))
Write-Host ("  load {0}/s x {1}s x {2} connections, port {3}, workers {4}, handler slots {5}, reps {6}" -f
    $Rate, $Duration, $Connections, $Port, $Workers, $Slots, $Reps)
Write-Host ("  tail {0}ms every {1}ms; heavy {2}" -f $StallMs, $StallPeriodMs,
    $(if ($HeavyMs -gt 0) {
            "1 in {0} requests is ?slow=1 and holds {1}ms, max with the stall (~{2} served)" -f
            $HeavyEvery, $HeavyMs, $expectedHeavy
        } else { 'off (the stall-only control shape)' }))
Write-Host ("  {0}" -f $occupancyLine)

function Copy-Workspace {
    param([string]$Dst)
    New-Item -ItemType Directory -Force -Path $Dst | Out-Null
    & robocopy $FrameworkDir $Dst /E /XD target .git "$FrameworkDir\target" "$FrameworkDir\benchmarks\comparators\target" /NFL /NDL /NJH /NJS /NP | Out-Null
    # robocopy: 0 = nothing to do, 1..7 = files copied, >=8 = failure.
    if ($LASTEXITCODE -ge 8) { throw ("robocopy '{0}' -> '{1}' failed (exit {2})" -f $FrameworkDir, $Dst, $LASTEXITCODE) }
}

function Get-TreeMap {
    param([string]$Root)
    $map = @{}
    Get-ChildItem -LiteralPath $Root -Recurse -File -Force |
        Where-Object { $_.FullName -notmatch '\\target\\' } |
        ForEach-Object {
            $rel = $_.FullName.Substring($Root.Length).TrimStart('\')
            $map[$rel] = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash
        }
    return $map
}

Write-Host '  exporting the framework workspace ...'
foreach ($t in $trees) {
    Copy-Workspace $t.Path
    Write-Host ("    {0,-9} -> {1}" -f $t.Label, $t.Path)
}

$boundedTree = $trees[0].Path
$unboundedTree = if ($Self) { $trees[0].Path } else { $trees[1].Path }

if (-not $Self) {
    $patchedPath = Join-Path $unboundedTree $engineRel
    # Read and write through .NET so the file's UTF-8 comments survive: Windows PowerShell's
    # Get-Content assumes ANSI without a BOM, which would mangle every em dash in the copy that the
    # A/B then builds. The tree-diff guard would still pass; the source would not be the source.
    $patchedText = [IO.File]::ReadAllText($patchedPath)
    $hits = [regex]::Matches($patchedText, $declaration)
    if ($hits.Count -ne 1) {
        throw ("the exported copy no longer holds exactly one '{0}' (found {1}); the bulk copy is not the source this script checked" -f $declaration, $hits.Count)
    }
    $replacement = 'pub const ADMISSION_SCAN_WINDOW: usize = usize::MAX / 2;'
    $patchedText = $patchedText.Remove($hits[0].Index, $hits[0].Length).Insert($hits[0].Index, $replacement)
    [IO.File]::WriteAllText($patchedPath, $patchedText)
}

# Hash both trees before any build creates target/ inside them.
$hashBounded = Get-TreeMap $boundedTree
$hashUnbounded = Get-TreeMap $unboundedTree
# An -ExportDir whose own path contains \target\ makes Get-TreeMap drop every file, and then -Self
# compares nothing against nothing and passes. An empty map is always a broken export.
if ($hashBounded.Count -eq 0 -or $hashUnbounded.Count -eq 0) {
    Write-Host ("a tree hash map is empty ({0} / {1} files): the export filter matched nothing" -f $hashBounded.Count, $hashUnbounded.Count) -ForegroundColor Red
    Write-Host '  keep -ExportDir outside any path that holds a \target\ segment, then run again'
    exit 2
}
$allKeys = @($hashBounded.Keys + $hashUnbounded.Keys | Sort-Object -Unique)
$difference = @($allKeys | Where-Object {
        -not $hashBounded.ContainsKey($_) -or -not $hashUnbounded.ContainsKey($_) -or
        $hashBounded[$_] -ne $hashUnbounded[$_]
    })
$expected = if ($Self) { @() } else { @($engineRel) }
if (($difference -join ';') -ne ($expected -join ';')) {
    Write-Host ("the two exported trees differ in {0} path(s):" -f $difference.Count) -ForegroundColor Red
    Write-Host ("  {0}" -f ($difference -join ', '))
    Write-Host ("  expected exactly: {0}" -f $(if ($expected.Count) { $expected -join ', ' } else { 'nothing (-Self copies one tree)' }))
    exit 2
}
Write-Host ("  tree diff: {0}" -f $(if ($difference.Count) { $difference -join ', ' } else { 'none (same tree)' }))

function Build-Serve {
    param([string]$Tree)
    Write-Host ("  building {0} (release, lto = fat) ..." -f $Tree)
    Push-Location $Tree
    try { & cargo build --release -p aether-tests --example sched_serve } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw ("cargo build failed in {0} (exit {1})" -f $Tree, $LASTEXITCODE) }
    $exe = Join-Path $Tree 'target\release\examples\sched_serve.exe'
    if (-not (Test-Path $exe)) { throw ("the build reported success but {0} is missing" -f $exe) }
    return $exe
}

$exeBounded = Build-Serve $boundedTree
$exeUnbounded = if ($Self) { $exeBounded } else { Build-Serve $unboundedTree }

$shaBounded = (Get-FileHash -LiteralPath $exeBounded -Algorithm SHA256).Hash
$shaUnbounded = (Get-FileHash -LiteralPath $exeUnbounded -Algorithm SHA256).Hash
if (-not $Self -and $shaBounded -eq $shaUnbounded) {
    Write-Host 'the two builds are byte-identical: the second build did not use the patched tree' -ForegroundColor Red
    Write-Host '  (the two copies have different absolute roots, so two real builds cannot hash equal)'
    exit 2
}

$setup = @(
    ("window={0}" -f $Window),
    ("unbounded=usize::MAX / 2"),
    ("patched_line={0}" -f $(if ($Self) { 'none (-Self)' } else { 'pub const ADMISSION_SCAN_WINDOW: usize = usize::MAX / 2;' })),
    ("path={0}" -f $Path),
    ("expect={0}" -f $Expect),
    ("stall_ms={0}" -f $StallMs),
    ("stall_period_ms={0}" -f $StallPeriodMs),
    ("heavy_ms={0}" -f $HeavyMs),
    ("heavy_every={0}" -f $(if ($HeavyMs -gt 0) { "$HeavyEvery" } else { 'off' })),
    ("urls={0}" -f $urls.Count),
    ("expected_heavy={0}" -f $expectedHeavy),
    ("handler_slots={0}" -f $Slots),
    ("workers={0}" -f $Workers),
    ("rate={0}" -f $Rate),
    ("connections={0}" -f $Connections),
    ("duration_s={0}" -f $Duration),
    ("handler_ms={0}" -f $handlerMs),
    ("mean_hold_ms={0:0.0000}" -f $meanHoldMs),
    ("occupancy={0:0.0000}" -f $occupancy),
    ("occupancy_bar={0:0.00}" -f $occupancyBar),
    ("window32_sha256={0}" -f $shaBounded),
    ("windowfull_sha256={0}" -f $shaUnbounded),
    ("loadgen_sha256={0}" -f (Get-FileHash -LiteralPath $Loadgen -Algorithm SHA256).Hash),
    ("tree_diff={0}" -f $(if ($Self) { 'none' } else { $engineRel }))
)
Set-Content -Path (Join-Path $OutDir 'setup.txt') -Value $setup -Encoding Ascii

# Both arms inherit the same shape; Invoke-LoadArm sets the worker count per arm.
$env:AETHER_SCHED_SLOTS = "$Slots"
$env:AETHER_SCHED_STALL_MS = "$StallMs"
$env:AETHER_SCHED_STALL_PERIOD_MS = "$StallPeriodMs"
$env:AETHER_SCHED_HEAVY_MS = "$HeavyMs"
$expectFile = Join-Path $OutDir 'expect_body.txt'
# Byte-for-byte, no trailing newline: the generator compares the body exactly, and PS 5.1 strips
# quotes out of a JSON argv on the way to a native exe.
[IO.File]::WriteAllText($expectFile, $Expect)
$probeUrl = "http://127.0.0.1:{0}/sched-stats" -f $Port

$rows = @()
try {
    for ($rep = 1; $rep -le $Reps; $rep++) {
        # Rotate which arm goes first so an ordering effect cannot masquerade as a window effect.
        $order = @('window32', 'windowfull')
        if ($rep % 2 -eq 0) { $order = @('windowfull', 'window32') }
        foreach ($arm in $order) {
            $exe = if ($arm -eq 'window32') { $exeBounded } else { $exeUnbounded }
            $rows += Invoke-LoadArm -Name $arm -Exe $exe -Loadgen $Loadgen -Port $Port -Path $urls `
                -ExpectFile $expectFile -OutDir $OutDir -Rate $Rate -Duration $Duration `
                -Connections $Connections -Rep $rep -ArmWorkers $Workers -ProbeUrl $probeUrl
            Start-Sleep -Milliseconds 500
        }
    }
} catch {
    # Invoke-LoadArm throws when the arm could not be set up - a held port, a banner that names
    # another binary, a server that never listened. Left alone, `powershell -File` would exit 1,
    # the same code as "the regime was never reached", which is a scientific refusal, not a
    # broken setup. No rows.csv is written, so nothing can be read as a result.
    Write-Host ''
    Write-Host ("a rep could not be measured: {0}" -f $_.Exception.Message) -ForegroundColor Red
    Write-Host '  setup failure (exit 2), not a refused regime: nothing about the window was tested'
    exit 2
}

# The generator prints p95 but Invoke-LoadArm's row carries p50/p99; read p95 from the rep's own
# output, and the queue figures from the probe - never from a value this script remembers.
foreach ($r in $rows) {
    $loadPath = Join-Path $OutDir ("{0}_{1}_load.txt" -f $r.Arm, $r.Rep)
    $p95 = $null; $scheduled = $null
    if (Test-Path $loadPath) {
        $loadText = Get-Content -LiteralPath $loadPath -Raw
        if ($loadText -match 'latency_us: p50=\d+ p95=(\d+)') { $p95 = [int]$Matches[1] }
        # The schedule's own size, from the arm that ran it: the heavy count is a share of this
        # figure, not of a rate this script recomputed.
        if ($loadText -match 'scheduled=(\d+)') { $scheduled = [int64]$Matches[1] }
    }
    $r | Add-Member -NotePropertyName P95 -NotePropertyValue $p95
    $r | Add-Member -NotePropertyName Scheduled -NotePropertyValue $scheduled

    $probePath = Join-Path $OutDir ("{0}_{1}_probe.txt" -f $r.Arm, $r.Rep)
    $peakQueue = $null; $halts = $null; $windowSeen = $null; $slotsSeen = $null
    $heavyServed = $null; $heavySeen = $null; $admitted = $null; $skippedUnfit = $null
    if (Test-Path $probePath) {
        $probeText = Get-Content -LiteralPath $probePath -Raw
        if ($probeText -match '"peak_queue"\s*:\s*(\d+)') { $peakQueue = [int]$Matches[1] }
        if ($probeText -match '"scan_window_halts"\s*:\s*(\d+)') { $halts = [int64]$Matches[1] }
        if ($probeText -match '"scan_window"\s*:\s*(\d+)') { $windowSeen = [int64]$Matches[1] }
        if ($probeText -match '"handler_slots"\s*:\s*(\d+)') { $slotsSeen = [int]$Matches[1] }
        if ($probeText -match '"heavy_served"\s*:\s*(\d+)') { $heavyServed = [int64]$Matches[1] }
        if ($probeText -match '"heavy_ms"\s*:\s*(\d+)') { $heavySeen = [int]$Matches[1] }
        if ($probeText -match '"admitted"\s*:\s*(\d+)') { $admitted = [int64]$Matches[1] }
        if ($probeText -match '"skipped_unfit"\s*:\s*(\d+)') { $skippedUnfit = [int64]$Matches[1] }
    }
    $r | Add-Member -NotePropertyName PeakQueue -NotePropertyValue $peakQueue
    $r | Add-Member -NotePropertyName ScanWindowHalts -NotePropertyValue $halts
    $r | Add-Member -NotePropertyName ScanWindow -NotePropertyValue $windowSeen
    $r | Add-Member -NotePropertyName HandlerSlots -NotePropertyValue $slotsSeen
    $r | Add-Member -NotePropertyName HeavyServed -NotePropertyValue $heavyServed
    $r | Add-Member -NotePropertyName HeavyMs -NotePropertyValue $heavySeen
    $r | Add-Member -NotePropertyName Admitted -NotePropertyValue $admitted
    $r | Add-Member -NotePropertyName SkippedUnfit -NotePropertyValue $skippedUnfit
    # try_admit attempts per admitted request: a live position the walk examines makes one attempt,
    # a refusal lands in skipped_unfit and a success in admitted. A stale entry is examined without
    # an attempt and counted in neither, so this is attempts per admission, not examinations; per
    # admission it is comparable across arms with different queue depths, which raw counts are not.
    $attempts = if ($null -ne $admitted -and $null -ne $skippedUnfit -and $admitted -gt 0) {
        ([double]$admitted + [double]$skippedUnfit) / [double]$admitted
    } else { $null }
    $r | Add-Member -NotePropertyName AttemptsPerAdmit -NotePropertyValue $attempts
}

$rows | Export-Csv -Path (Join-Path $OutDir 'rows.csv') -NoTypeInformation

function Show-Arm {
    param([string]$Arm)
    $good = @($rows | Where-Object { $_.Arm -eq $Arm -and $_.Usable })
    $bad = @($rows | Where-Object { $_.Arm -eq $Arm -and -not $_.Usable })
    if ($good.Count -eq 0) {
        Write-Host ("  {0,-10}: no usable rep ({1} rejected)" -f $Arm, $bad.Count) -ForegroundColor Red
        return $null
    }
    $spread = $good | ForEach-Object { [double]$_.P99 } | Measure-Object -Minimum -Maximum
    # The window and the slot count are identities, not statistics. A median of an identity is
    # printed through a double, and usize::MAX / 2 does not survive that: the unbounded arm read
    # back as ...780000 instead of ...775807, which is the one figure this experiment must not
    # round. Distinct values are listed as they were reported; the checks below compare them.
    $windows = @($good | ForEach-Object { "$($_.ScanWindow)" } | Sort-Object -Unique)
    $slots = @($good | ForEach-Object { "$($_.HandlerSlots)" } | Sort-Object -Unique)
    $heavies = @($good | ForEach-Object { "$($_.HeavyServed)" } | Sort-Object -Unique)
    Write-Host ("  {0,-10}: reps={1} rps={2} p50={3}us p95={4}us p99={5}us (p99 spread {6}..{7}) cpu={8}us/req peak_rss={9}MB queue_max={10} halts={11} window={12} slots={13} heavy={14} admitted={15} tries/admit={16:0.0}{17}" -f
        $Arm, $good.Count, (Get-ArmMedian $good 'Rps'), (Get-ArmMedian $good 'P50'),
        (Get-ArmMedian $good 'P95'), (Get-ArmMedian $good 'P99'), $spread.Minimum, $spread.Maximum,
        (Get-ArmMedian $good 'UsCpu'), (Get-ArmMedian $good 'PeakRssMb'),
        (Get-ArmMedian $good 'PeakQueue'), (Get-ArmMedian $good 'ScanWindowHalts'),
        ($windows -join '/'), ($slots -join '/'), ($heavies -join '/'),
        (Get-ArmMedian $good 'Admitted'), (Get-ArmMedian $good 'AttemptsPerAdmit'),
        $(if ($bad.Count) { "  (rejected $($bad.Count))" } else { '' }))
    return , $good
}

Write-Host ''
Write-Host 'per-arm medians over usable reps (exit 0 and the generator said PASS):'
$goodBounded = Show-Arm 'window32'
$goodUnbounded = Show-Arm 'windowfull'
Write-Host ("raw rows: {0}" -f (Join-Path $OutDir 'rows.csv'))
Write-Host ("setup   : {0}" -f (Join-Path $OutDir 'setup.txt'))

if ($null -eq $goodBounded -or $null -eq $goodUnbounded) {
    Write-Host ''
    Write-Host 'one arm produced no usable rep: there is no comparison to read. The rejected rows are' -ForegroundColor Red
    Write-Host 'in rows.csv with their evidence; a rejected arm is re-run, not averaged.' -ForegroundColor Red
    exit 1
}

# The comparison driver's re-run bar, applied per arm: more than one rejected rep and the block is
# re-run whole. A rejected rep did not deliver the offered load, so its arm never ran at the shape
# the row names; with two missing, the surviving median is drawn from at most three reps of a shape
# that varied, and both percentages would describe that variation rather than the window.
$overRejected = @($rows | Group-Object -Property Arm | Where-Object {
        @($_.Group | Where-Object { -not $_.Usable }).Count -gt 1 })
if ($overRejected.Count -gt 0) {
    Write-Host ''
    foreach ($g in $overRejected) {
        $rejectedCount = @($g.Group | Where-Object { -not $_.Usable }).Count
        Write-Host ("{0}: {1} rejected rep(s) of {2}, more than the declared 1 - re-run the block whole at the same shape, do not read it" -f
            $g.Name, $rejectedCount, $g.Count) -ForegroundColor Red
    }
    Write-Host 'the rejected rows and their generator output are in rows.csv and beside it' -ForegroundColor Red
    exit 1
}

# Every usable rep has to say which window answered. A missing probe is not "no data": it is a
# measurement that cannot show it varied the thing it claims to vary.
$unreadable = @($goodBounded + $goodUnbounded | Where-Object { $null -eq $_.ScanWindow -or $null -eq $_.ScanWindowHalts -or $null -eq $_.PeakQueue })
if ($unreadable.Count -gt 0) {
    Write-Host ''
    Write-Host ("{0} usable rep(s) have no readable /sched-stats probe - the window and the queue depth they ran under are unproven" -f $unreadable.Count) -ForegroundColor Red
    Write-Host '  a probe that failed is written as the failure beside the rep; read it, do not average over it'
    exit 1
}
# p95 is read from the rep's own generator output, not from the row: a usable row whose output the
# parser could not read would otherwise enter the median as zero.
$noP95 = @($goodBounded + $goodUnbounded | Where-Object { $null -eq $_.P95 })
if ($noP95.Count -gt 0) {
    Write-Host ''
    Write-Host ("{0} usable rep(s) carry no p95 in their generator output - the latency comparison would be built on a missing figure" -f $noP95.Count) -ForegroundColor Red
    exit 1
}
# A -Self floor is read from paired reps, so a usable rep whose counterpart is not usable is half a
# floor: the pair tables compare rep n of one arm against rep n of the other, and a floor computed
# over the survivors of an undeclared subset is neither the floor nor the mix of this shape. The
# floor therefore refuses the whole run instead of dropping the pair. The two-build A/B has no
# paired statistic (its medians are per arm and its mix gate names the rep), so there it is read
# under the declared bar above: one rejected rep per arm is tolerated, more is not.
$unpaired = @()
if ($Self) {
    $unpaired = @($goodBounded | ForEach-Object {
            $b = $_
            if (@($goodUnbounded | Where-Object { $_.Rep -eq $b.Rep }).Count -ne 1) { $b.Rep }
        })
}
if ($unpaired.Count -gt 0) {
    Write-Host ''
    Write-Host ("-Self: usable rep(s) {0} have no usable counterpart in the other arm" -f ($unpaired -join ', ')) -ForegroundColor Red
    Write-Host '  the floor is a spread across pairs, and a pair with one rep is not compared - re-run the'
    Write-Host '  block whole at this shape (a shape that loses a rep is near its capacity edge)'
    exit 1
}

# The heavy gates, only when the shape asks for a heavy class. A rep that served none queued work of
# one cost, and the first run of this shape measured a null for exactly that reason; a rep whose
# probe echoes a different -HeavyMs was launched with an environment that never reached the server.
# The count itself is a property of the schedule the client was handed, not of the arm: the
# generator rotates its URL list by global slot, so both arms are served one mix and neither can
# vary it.
if ($HeavyMs -gt 0) {
    $wrongHeavy = @($goodBounded + $goodUnbounded | Where-Object { $null -eq $_.HeavyServed -or $_.HeavyMs -ne $HeavyMs })
    if ($wrongHeavy.Count -gt 0) {
        Write-Host ''
        Write-Host ("{0} usable rep(s) did not report the heavy shape they were launched with (-HeavyMs {1})" -f
            $wrongHeavy.Count, $HeavyMs) -ForegroundColor Red
        Write-Host '  a probe whose heavy_ms is absent or different proves the server ran another shape'
        exit 1
    }
    $noScheduled = @($goodBounded + $goodUnbounded | Where-Object { $null -eq $_.Scheduled -or $_.Scheduled -le 0 })
    if ($noScheduled.Count -gt 0) {
        Write-Host ''
        Write-Host ("{0} usable rep(s) carry no scheduled= line, so the heavy count they served has nothing to be checked against" -f $noScheduled.Count) -ForegroundColor Red
        exit 1
    }
    # Fewer heavies than scheduled/HeavyEvery means the generator was not handed this mix; more means
    # the server answered requests the schedule did not contain. The tolerance is derived, not a band:
    # at most one request per connection is still in flight when the server stops, so at most
    # ceil(Connections / HeavyEvery) heavies can be unanswered, plus the heavies among the sends the
    # generator's own 99% delivery bar lets fail (1% of the schedule). A flat 5% was wide enough to
    # accept a 21-entry cycle as 1-in-20 on 2026-11-09 (571 heavies of 600); this floor is 587.
    $badCounts = @($goodBounded + $goodUnbounded | ForEach-Object {
            $expected = [Math]::Floor([double]$_.Scheduled / [double]$HeavyEvery)
            $tolerance = [Math]::Ceiling([double]$Connections / [double]$HeavyEvery) + [Math]::Ceiling(0.01 * $expected)
            if ($_.HeavyServed -lt $expected - $tolerance -or $_.HeavyServed -gt $expected) {
                [pscustomobject]@{ Arm = $_.Arm; Rep = $_.Rep; Served = $_.HeavyServed; Expected = $expected; Tolerance = $tolerance }
            }
        })
    if ($badCounts.Count -gt 0) {
        Write-Host ''
        Write-Host ("{0} usable rep(s) served a heavy count the schedule does not explain (one in {1})" -f
            $badCounts.Count, $HeavyEvery) -ForegroundColor Red
        foreach ($b in $badCounts) {
            Write-Host ("  {0} rep {1}: served {2}, schedule carries {3} (allowed from {4})" -f
                $b.Arm, $b.Rep, $b.Served, $b.Expected, ($b.Expected - $b.Tolerance)) -ForegroundColor Red
        }
        Write-Host '  a rep without its declared mix queued work of one cost: a rotated admission order is'
        Write-Host '  then a permutation of identical jobs and its percentiles answer nothing. This run'
        Write-Host '  cannot describe what the window defers; rebuild the load generator and re-run.'
        exit 1
    }
    # The cross-arm mix exists only where both arms ran. The -Self floor refuses an unpaired rep
    # outright; the A/B tolerates one rejection per arm under the declared bar, and that rep's own
    # served count was checked against its schedule above.
    $paired = @($goodBounded | Where-Object {
            $b = $_
            @($goodUnbounded | Where-Object { $_.Rep -eq $b.Rep }).Count -eq 1
        })
    $mix = @($paired | ForEach-Object {
            $b = $_
            $u = @($goodUnbounded | Where-Object { $_.Rep -eq $b.Rep })[0]
            $hi = [Math]::Max([double]$b.HeavyServed, [double]$u.HeavyServed)
            $rel = [Math]::Abs([double]$b.HeavyServed - [double]$u.HeavyServed) / $hi
            if ($rel -gt 0.03) {
                [pscustomobject]@{ Rep = $b.Rep; Bounded = $b.HeavyServed; Full = $u.HeavyServed; Rel = $rel }
            }
        })
    if ($mix.Count -gt 0) {
        Write-Host ''
        Write-Host ("{0} rep(s) had arms that served different heavy loads (bar: 3% of the larger)" -f $mix.Count) -ForegroundColor Red
        foreach ($m in $mix) {
            Write-Host ("  rep {0}: window32 {1} vs windowfull {2} heavy requests ({3:0.0}% apart)" -f
                $m.Rep, $m.Bounded, $m.Full, ($m.Rel * 100)) -ForegroundColor Red
        }
        Write-Host '  the latency delta would price that mix difference, not the admission order; the run is'
        Write-Host '  refused rather than summarised.'
        exit 1
    }
}
$wrongWindow = @($goodBounded | Where-Object { $_.ScanWindow -ne $Window })
if ($wrongWindow.Count -gt 0) {
    Write-Host ''
    Write-Host ("a window32 arm reports scan_window = {0}, not {1} - it is not the bounded build" -f $wrongWindow[0].ScanWindow, $Window) -ForegroundColor Red
    exit 2
}
if (-not $Self) {
    # "Not 32" is not enough: a finite window wider than this run's peak queue would pass as
    # unbounded without being the constant the criteria name.
    $unboundedWindow = 9223372036854775807
    $stillBounded = @($goodUnbounded | Where-Object { $_.ScanWindow -ne $unboundedWindow })
    if ($stillBounded.Count -gt 0) {
        Write-Host ''
        Write-Host ("a windowfull rep reports scan_window = {0}, not {1} - the running code does not hold the constant" -f $stillBounded[0].ScanWindow, $unboundedWindow) -ForegroundColor Red
        Write-Host '  this experiment compares the tree against usize::MAX / 2; refusing the run'
        exit 2
    }
    $halted = @($goodUnbounded | Where-Object { $_.ScanWindowHalts -ne 0 })
    if ($halted.Count -gt 0) {
        Write-Host ''
        Write-Host ("a windowfull rep still recorded {0} scan-window halt(s): its walk was truncated by a finite window" -f $halted[0].ScanWindowHalts) -ForegroundColor Red
        Write-Host '  the two arms were not the two policies this experiment needs; refusing the run'
        exit 2
    }
}

# The regime gate. Without a truncated walk the window never changed an admission order, and a
# percentile difference would be describing something else. Per rep, not on the median: a run where
# one rep never filled the queue and another did is not one regime, and the median would hide it.
# The halt counter is lifetime and connection admission walks the same queue, so a halt alone is not
# enough: the rep's own peak queue must also be above the window, or the truncation it reported
# came from setup rather than from the load this experiment shaped.
$unreached = @($goodBounded | Where-Object { $_.ScanWindowHalts -le 0 -or $_.PeakQueue -le $Window })
if ($unreached.Count -gt 0) {
    Write-Host ''
    Write-Host ("{0} of {1} usable window32 rep(s) did not reach the window:" -f $unreached.Count, $goodBounded.Count) -ForegroundColor Red
    foreach ($b in $unreached) {
        $why = if ($b.ScanWindowHalts -le 0) { 'no scan-window halt' } else { 'queue never passed the window' }
        Write-Host ("  rep {0}: {1} (halts {2}, queue max {3}, window {4})" -f
            $b.Rep, $why, $b.ScanWindowHalts, $b.PeakQueue, $Window) -ForegroundColor Red
    }
    Write-Host 'the queue never passed the window in those reps, so the two arms could not have admitted' -ForegroundColor Red
    Write-Host 'different jobs and their percentiles do not belong in this comparison. This run cannot' -ForegroundColor Red
    Write-Host 'answer PROB-0037; lengthen -StallMs (each window must collect more than the window plus' -ForegroundColor Red
    Write-Host 'the slots), raise -Rate or -Connections, or lower -Slots, then run it again.' -ForegroundColor Red
    exit 1
}

Write-Host ''
Write-Host 'the pre-declared criteria (PROB-0037):'
Write-Host '  CONFIRM only if windowfull lowers p95/p99 by more than the -Self noise floor while its'
Write-Host '  pump cost - try_admit attempts per admitted request as counted, and cpu/req as sampled - is'
Write-Host '  measurable and smaller than the latency it buys; REFUTE if the gain does not reproduce'
Write-Host '  here, or the cost is unmeasurable or larger. The ruling is the owner''s.'
Write-Host ''
$b95 = Get-ArmMedian $goodBounded 'P95'
$b99 = Get-ArmMedian $goodBounded 'P99'
$u95 = Get-ArmMedian $goodUnbounded 'P95'
$u99 = Get-ArmMedian $goodUnbounded 'P99'
$bcpu = Get-ArmMedian $goodBounded 'UsCpu'
$ucpu = Get-ArmMedian $goodUnbounded 'UsCpu'
Write-Host ("window32 -> windowfull: p95 {0:0.0}%, p99 {1:0.0}%, cpu/req {2:0.0}% (ratio {3:0.00}x)" -f
    (($u95 - $b95) / $b95 * 100), (($u99 - $b99) / $b99 * 100), (($ucpu - $bcpu) / $bcpu * 100), ($ucpu / $bcpu))
# The counted cost of the walk, beside the sampled one: no timer is involved, so this is the figure
# a ruling can lean on even where cpu/req is inside the floor. It is work, not seconds.
$btries = Get-ArmMedian $goodBounded 'AttemptsPerAdmit'
$utries = Get-ArmMedian $goodUnbounded 'AttemptsPerAdmit'
if ($null -ne $btries -and $null -ne $utries) {
    Write-Host ("window32 -> windowfull: admission work {0:0.0}% ({1:0.0} -> {2:0.0} try_admit attempts per admitted request)" -f
        (($utries - $btries) / $btries * 100), $btries, $utries)
    Write-Host '  counted, not timed, and between-run phase moves it too: read it against the -Self work spread'
} else {
    Write-Host 'admission work: unreadable - a usable rep has no admitted/skipped_unfit pair in its probe'
}
if ($Self) {
    # The line above is one comparison of two medians. The noise floor is the spread of the same
    # comparison across reps; a single median pair hides it, and a delta read against a median
    # instead of that spread is the mistake this table exists to prevent.
    $pairs = @($goodBounded | ForEach-Object {
            $b = $_
            $u = @($goodUnbounded | Where-Object { $_.Rep -eq $b.Rep })
            # The pairing gate above guarantees exactly one; a miss here is a defect in this script.
            if ($u.Count -ne 1) { throw ("rep {0}: {1} counterpart rep(s) after the pairing gate" -f $b.Rep, $u.Count) }
            [pscustomobject]@{
                Rep = $b.Rep
                D95 = ([double]$u[0].P95 - [double]$b.P95) / [double]$b.P95 * 100
                D99 = ([double]$u[0].P99 - [double]$b.P99) / [double]$b.P99 * 100
                DCpu = ([double]$u[0].UsCpu - [double]$b.UsCpu) / [double]$b.UsCpu * 100
                HeavyB = $b.HeavyServed; HeavyU = $u[0].HeavyServed
                WorkB = $b.AttemptsPerAdmit; WorkU = $u[0].AttemptsPerAdmit
            }
        })
    if ($pairs.Count -gt 0) {
        Write-Host ''
        Write-Host 'same-binary pairs, one line per rep (second arm against the first, percent):'
        Write-Host ("  {0,-4} {1,9} {2,9} {3,9} {4,10} {5,14}" -f 'rep', 'p95', 'p99', 'cpu/req', 'heavy b/u', 'work b/u')
        foreach ($p in $pairs) {
            $work = if ($null -ne $p.WorkB -and $null -ne $p.WorkU) { "{0:0.0}/{1:0.0}" -f $p.WorkB, $p.WorkU } else { 'n/a' }
            Write-Host ("  {0,-4} {1,9:0.0} {2,9:0.0} {3,9:0.0} {4,10} {5,14}" -f $p.Rep, $p.D95, $p.D99, $p.DCpu,
                ("{0}/{1}" -f $p.HeavyB, $p.HeavyU), $work)
        }
        # Every column the comparison line prints needs its own spread: reading a p99 delta against
        # the p95 floor is how a noise-sized difference gets mistaken for an effect.
        $spreads = @(
            @{ Name = 'p95'; Values = @($pairs | ForEach-Object { $_.D95 }) },
            @{ Name = 'p99'; Values = @($pairs | ForEach-Object { $_.D99 }) },
            @{ Name = 'cpu/req'; Values = @($pairs | ForEach-Object { $_.DCpu }) },
            @{ Name = 'work'; Values = @($pairs | Where-Object { $null -ne $_.WorkB -and $null -ne $_.WorkU } |
                    ForEach-Object { ($_.WorkU - $_.WorkB) / $_.WorkB * 100 }) }
        )
        $parts = foreach ($s in $spreads) {
            $vals = @($s.Values)
            if ($vals.Count -eq 0) { continue }
            $mm = $vals | Measure-Object -Minimum -Maximum
            ('{0} {1:0.0}..{2:0.0}%' -f $s.Name, $mm.Minimum, $mm.Maximum)
        }
        Write-Host ("  same-binary spread over {0} pair(s): {1}" -f $pairs.Count, ($parts -join ', '))
        Write-Host '  that spread, not the printed median, is the floor for each column'
    }
    Write-Host 'noise floor: both arms are the same binary and tree. A real window delta has to beat the'
    Write-Host 'spread above, and a -Self run with no halt means this shape never reached the window.'
}
Write-Host 'These numbers were produced by the agent, in this session, on this box. They are not'
Write-Host 'published results; the owner re-runs them on his own machine before any ruling.'
exit 0
