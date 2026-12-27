<#
.SYNOPSIS
    Runs admission_ab.ps1 -CheckShape against shapes, one declared guard per case.

.DESCRIPTION
    The shape guards in admission_ab.ps1 are the reason a run is admissible: they refuse a shape the
    generator cannot deliver, and a guard that stops biting looks exactly like a guard that passed -
    no output, exit 0, and two release builds spent on a rep the arms cannot be read from. Each case
    below states one shape and the answer the tool must give it, checked against the tool's own
    output and exit code. No server, no load generator, no build: -CheckShape stops after the last
    pre-build guard, which is what makes these cases cheap enough to run on every ladder.

    Two arithmetic cases pin the figures the guards are made of (the per-connection slot and the
    arrival count), one pins the bar itself from an accepted run's own line and a second pins the
    value the bar is compared at (a 0.62 shape, in the gap the accepted 0.51 and refused 0.73 shapes
    leave open), and one pair pins that -CheckShape is the only thing that skips the load-generator
    check - a real run with the same missing generator is still refused. Guards that overlap are
    each given a shape only that guard refuses: a 200 ms heavy hold is refused by the occupancy model
    too, so its case uses a message the model does not produce.

    The cases pin figures formatted with {0:0.00}, which follows the host's culture. This suite
    therefore refuses a host that would print 0,29 rather than reporting seventeen broken guards.

    The case count is declared below. A case deleted from the table would otherwise shrink the run
    silently, and the suite would report a smaller pass as a full one.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework\tools\tests\admission_shape_fixtures.ps1
    # every case; exit 0 means every guard still answers the way this file says it does
#>
[CmdletBinding()]
param(
    [string]$Tool = ''
)

$ErrorActionPreference = 'Stop'
# A case whose hashtable key is misspelled would bind $null, which splats as nothing and silently
# tests the default shape instead: strict mode turns that into a named failure.
Set-StrictMode -Version 2

if (-not $Tool) { $Tool = Join-Path (Split-Path -Parent $PSScriptRoot) 'admission_ab.ps1' }
if (-not (Test-Path $Tool)) {
    Write-Host ("tool not found: {0}" -f $Tool) -ForegroundColor Red
    exit 2
}
$formatted = '{0:0.00}' -f 0.5
if ($formatted -ne '0.50') {
    Write-Host ("this host formats 0.5 as '{0}'; the cases pin en-US figures and cannot read it" -f $formatted) -ForegroundColor Red
    exit 2
}
# Never created: the missing-generator cases need a path that is certain not to exist.
$missingLoadgen = Join-Path ([IO.Path]::GetTempPath()) ('admission-shape-missing-{0}.exe' -f [guid]::NewGuid().ToString('N'))

# Name, arguments after -CheckShape (and, for the last pair, the mode), expected exit and one string
# the tool must print. The figure in each accepted case is the modelled occupancy, so a change to the
# handler term, the stall mean, the heavy mean or the bar moves a case that names it.
$cases = @(
    @{ Name = 'the stall-only default shape is accepted at 0.29'
       Args = @(); Exit = 0; Mode = 'check'; Match = 'modelled occupancy 0.29 (1.91ms per request over 8 slots at 1200/s' }
    @{ Name = 'the accepted line names the bar it was read against'
       Args = @(); Exit = 0; Mode = 'check'; Match = 'bar 0.60' }
    @{ Name = 'one heavy in twenty at 30ms is accepted at 0.51'
       Args = @('-HeavyMs', '30', '-HeavyEvery', '20'); Exit = 0; Mode = 'check'; Match = 'modelled occupancy 0.51 (3.39ms' }
    @{ Name = 'one heavy in ten at 30ms is refused at 0.73'
       Args = @('-HeavyMs', '30', '-HeavyEvery', '10'); Exit = 2; Mode = 'check'; Match = 'holds a slot 0.73 of the time' }
    # 0.62 exists only to pin the bar itself. Cases at 0.51 and 0.73 stay green for any bar in
    # between, so a comparison moved from 0.6 to 0.65 - while the printed line still said 0.60 -
    # would have passed the whole suite.
    @{ Name = 'a shape at 0.62 is refused, which pins the bar and not just its neighbourhood'
       Args = @('-StallMs', '62'); Exit = 2; Mode = 'check'; Match = 'holds a slot 0.62 of the time' }
    @{ Name = 'the track-174 shape is refused at 1.07'
       Args = @('-Rate', '3000', '-Connections', '64', '-Slots', '2', '-StallMs', '20'); Exit = 2; Mode = 'check'; Match = 'holds a slot 1.07 of the time' }
    @{ Name = 'a heavy class on a path that already carries a query is refused'
       Args = @('-HeavyMs', '30', '-HeavyEvery', '20', '-Path', '/tail?x=1'); Exit = 2; Mode = 'check'; Match = 'already carries a query' }
    @{ Name = 'a heavy class denser than one in four is refused'
       Args = @('-HeavyMs', '30', '-HeavyEvery', '3'); Exit = 2; Mode = 'check'; Match = 'too dense for a mix' }
    @{ Name = 'a heavy class under 200 scheduled requests is refused'
       Args = @('-Rate', '120', '-StallMs', '0', '-HeavyMs', '30', '-HeavyEvery', '20'); Exit = 2; Mode = 'check'; Match = 'too few to read' }
    @{ Name = 'a queue that cannot pass the window is refused'
       Args = @('-Connections', '40'); Exit = 2; Mode = 'check'; Match = 'not above the 32-job window' }
    @{ Name = 'a rate the generator cannot offer per connection is refused'
       Args = @('-Rate', '6000', '-Connections', '8'); Exit = 2; Mode = 'check'; Match = '750/s per connection' }
    @{ Name = 'a stall longer than one generator slot is refused'
       Args = @('-StallMs', '200'); Exit = 2; Mode = 'check'; Match = 'is longer than the generator''s 106.7ms per-connection slot' }
    # Without this case, deleting the guard changes nothing: the heavy hold alone pushes the modelled
    # occupancy to 21.75, so the shape is still refused, just for another reason.
    @{ Name = 'a heavy hold longer than one generator slot is refused'
       Args = @('-HeavyMs', '200'); Exit = 2; Mode = 'check'; Match = 'heavy hold is not shorter than the generator''s' }
    @{ Name = 'a stall that does not fit inside its own period is refused'
       Args = @('-StallMs', '600', '-StallPeriodMs', '500'); Exit = 2; Mode = 'check'; Match = 'stall shape must be 0 <= -StallMs < -StallPeriodMs' }
    # 30 ms collects 36 arrivals, which is above the 32-job window but not above window + slots: a
    # guard thinned to `-le $Window` would accept it, while 5 ms (6 arrivals) is refused either way.
    @{ Name = 'a stall that collects more than the window but not more than window + slots is refused'
       Args = @('-StallMs', '30'); Exit = 2; Mode = 'check'; Match = 'collects 36.0 requests' }
    @{ Name = '-CheckShape does not need a load generator'
       Args = @('-Loadgen', $missingLoadgen); Exit = 0; Mode = 'check'; Match = 'modelled occupancy 0.29' }
    @{ Name = 'a real run still refuses the same missing load generator'
       Args = @('-Loadgen', $missingLoadgen); Exit = 2; Mode = 'run'; Match = 'the load generator is missing' }
)

# A table with a case deleted is still a green run; the declared count is what makes the deletion a
# failure instead. Update it when a case is added on purpose.
$declaredCases = 17
if ($cases.Count -ne $declaredCases) {
    Write-Host ("the table holds {0} cases, not the {1} this file declares" -f $cases.Count, $declaredCases) -ForegroundColor Red
    exit 1
}

$results = New-Object System.Collections.Generic.List[object]

function Invoke-Case {
    param(
        [Parameter(Mandatory)][string]$Name,
        # Not mandatory: the first two cases drive the default shape and bind an empty array.
        [string[]]$Args = @(),
        [Parameter(Mandatory)][int]$Exit,
        [Parameter(Mandatory)][string]$Mode,
        [Parameter(Mandatory)][string]$Match
    )
    $psArgs = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $Tool)
    if ($Mode -eq 'check') { $psArgs += '-CheckShape' }
    $psArgs += $Args
    $out = ''
    $code = -1
    try {
        $out = & powershell.exe @psArgs 2>&1 | Out-String
        $code = $LASTEXITCODE
    } catch {
        # Under Stop, a native stderr line can arrive as a terminating error. That is this case
        # failing, not the suite crashing: keep the message as the output it prints and let the exit
        # check report it.
        $out = "$out`n$_"
    }
    $why = @()
    if ($code -ne $Exit) { $why += ("exit {0}, wanted {1}" -f $code, $Exit) }
    if (-not $out.Contains($Match)) { $why += ("output does not contain '{0}'" -f $Match) }
    # A tripwire for the seam rather than a per-case guarantee: a case that reached the banner has
    # read the machine and built something, so its verdict would be about the box and not the shape.
    if ($out.Contains('admission-ab:')) { $why += 'reached the banner and the build section' }
    $ok = $why.Count -eq 0
    $results.Add([pscustomobject]@{ Name = $Name; Ok = $ok; Why = ($why -join '; '); Out = $out })
    Write-Host ("{0}  {1}" -f $(if ($ok) { 'PASS' } else { 'FAIL' }), $Name) -ForegroundColor $(if ($ok) { 'Gray' } else { 'Red' })
    if (-not $ok) {
        foreach ($w in $why) { Write-Host ("        {0}" -f $w) -ForegroundColor Red }
        Write-Host '        tool output:' -ForegroundColor DarkGray
        foreach ($line in ($out -split "`r?`n")) { Write-Host ("        | {0}" -f $line) -ForegroundColor DarkGray }
    }
}

foreach ($c in $cases) {
    Invoke-Case -Name $c.Name -Args $c.Args -Exit $c.Exit -Mode $c.Mode -Match $c.Match
}

$failed = @($results | Where-Object { -not $_.Ok }).Count
Write-Host ''
Write-Host ("{0} cases, {1} passed, {2} failed" -f $results.Count, ($results.Count - $failed), $failed)
if ($failed -gt 0) { exit 1 }
Write-Host 'every shape guard answered as this file declares'
exit 0
