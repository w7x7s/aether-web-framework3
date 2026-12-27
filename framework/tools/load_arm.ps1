#Requires -Version 5.1
<#
.SYNOPSIS
    The arm-identity rules every measurement arm in this repository has to satisfy, in one place.

.DESCRIPTION
    A measurement arm is: start one server process, prove it is the process answering the port, run
    the open-loop generator against it, and read that process' own CPU and peak working set around
    the run. `pgo_ab.ps1` does that twice; `workers_sweep.ps1` does it N times. The rules below are
    why either answer is worth reading, so they live here rather than being copied — a copied guard
    is a guard that gets left behind when the reason for it is found again.

    What each guard exists for, in the order it fires:
      * A port that already answers before the arm starts means the run would measure whatever is
        holding it. The first A/B here did exactly that: six arms of plausible-looking rows, none of
        them describing the binary named in the row.
      * The banner is the arm's own statement of what it became — the port it bound and the worker
        count the runtime actually has. Checked, not assumed.
      * A server that survives Stop-Process leaves the port held for the next arm, so the comparison
        quietly stops being one. Refusing to continue is the whole point of the check.
      * The expected body travels as a file: PowerShell 5.1 strips the quotes out of a JSON argument
        on its way to a native exe, which made every rep of an otherwise healthy run a body mismatch.

    `us_cpu_per_request` is the server process' own CPU seconds divided by the requests it answered —
    the only figure a co-located generator cannot contaminate.

    `HostCpu` is the box's own utilization across the rep, from the raw Windows counters sampled on
    both sides of the run. A rejected rep then says whether the machine was busy while it ran,
    instead of leaving the reader to guess between the server and the host. It is total
    utilization — this arm and this generator are inside it — so it is not an external-load
    counter, and a high reading is context, never a result.

    `-ProbeUrl` is optional and off by default. It asks an arm that exposes live counters for them
    once, after the CPU and RSS readings have been taken and before the stop, and writes the answer
    beside the rep as `<stem>_probe.txt`. Reading the counters first keeps the probe request out of
    `us_cpu_per_request`; a failed probe is written as the failure rather than omitted.

    `-ArmCell` names the response-header cell an arm was built to serve (`base`, `nid`, `nct`,
    `norm`). The arm states its cell on a `Variant:` banner line before the framework's own banner,
    and the row carries the value that line reports rather than the one requested, so a copied or
    swapped binary is refused instead of recorded as the cell its label named.

    `-ExpectAllocs` is the allocation instrument's own guard. With it the arm must answer
    `GET /__alloc` before and after the load, and the row carries the process allocator's count of
    allocation events between the two reads, divided by the generator's completed requests. That is
    the allocator's count, not a tally of allocations read off the source. Without the switch no
    request is made and the columns stay empty - which is how the control build (the same source
    with the counter compiled out) is measured, so the counter's own cost can be separated from a
    header effect.

    `CtxSwitch` is the server process' own thread context-switch count across the rep, summed from
    the raw per-thread Windows counters filtered by this process id. It is a supporting indicator
    only: it does not distinguish an IOCP completion delivered on another thread from any other
    scheduling event, and a thread that exits during the rep takes its count with it, so the figure
    is a lower bound on what happened inside the process.

.PARAMETER Name
    Arm label, used for the row and for the per-arm evidence files under -OutDir.

.PARAMETER ArmWorkers
    AETHER_WORKERS for this arm. 0 means inherit, which is how the runtime's own default is measured
    instead of assumed.

.EXAMPLE
    . framework\tools\load_arm.ps1
    $row = Invoke-LoadArm -Name w1 -Exe $exe -Loadgen $gen -Port 3199 -Path '/health' `
        -ExpectFile $expect -OutDir $dir -Rate 5000 -Duration 10 -Connections 64 -ArmWorkers 1 -Rep 1
#>

function Test-PortFree {
    param([int]$Port)
    try {
        $client = New-Object System.Net.Sockets.TcpClient
        $client.Connect('127.0.0.1', $Port)
        $client.Close()
        return $false
    }
    catch { return $true }
}

function Wait-Port {
    param([int]$Port, [int]$TimeoutSec)
    $deadline = (Get-Date).AddSeconds($TimeoutSec)
    while ((Get-Date) -lt $deadline) {
        try {
            $client = New-Object System.Net.Sockets.TcpClient
            $client.Connect('127.0.0.1', $Port)
            $client.Close()
            return $true
        }
        catch { Start-Sleep -Milliseconds 100 }
    }
    return $false
}

function Get-HostCpuSample {
    # Per-core raw counters rather than Get-Counter: the class and counter names are not localized,
    # and two samples delimited by the run give the box's average utilization over that window
    # instead of one instant. `_Total` is skipped because this machine reports it as an average of
    # the cores while other Windows builds report a sum; averaging the cores is the same figure on
    # both.
    $cores = @(Get-CimInstance Win32_PerfRawData_PerfOS_Processor -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -ne '_Total' })
    if ($cores.Count -eq 0) { return $null }
    $sample = @{}
    foreach ($c in $cores) {
        $sample[$c.Name] = @([double]$c.PercentProcessorTime, [double]$c.TimeStamp_Sys100NS)
    }
    return $sample
}

function Get-HostCpuPercent {
    param($Before, $After)
    if ($null -eq $Before -or $null -eq $After) { return $null }
    $sum = 0.0; $count = 0
    foreach ($name in $Before.Keys) {
        if (-not $After.ContainsKey($name)) { continue }
        $span = $After[$name][1] - $Before[$name][1]
        if ($span -le 0) { continue }
        $pct = 100.0 * ($After[$name][0] - $Before[$name][0]) / $span
        if ($pct -lt 0) { $pct = 0 } elseif ($pct -gt 100) { $pct = 100 }
        $sum += $pct; $count++
    }
    if ($count -eq 0) { return $null }
    return [math]::Round($sum / $count, 1)
}

function Get-ContextSwitchSample {
    # Per-thread raw counters for this process only. The box's total would include the generator and
    # every other process, and this column is only ever read as the server's own scheduling
    # activity. A thread that exits mid-rep takes its count with it, so the delta is a lower bound.
    param([int]$ProcessId)
    try {
        $threads = @(Get-CimInstance Win32_PerfRawData_PerfProc_Thread `
            -Filter ("IDProcess = {0}" -f $ProcessId) -ErrorAction Stop)
    } catch { return $null }
    if ($threads.Count -eq 0) { return $null }
    $sum = 0.0
    foreach ($t in $threads) { $sum += [double]$t.ContextSwitchesPerSec }
    return $sum
}

function Get-ArmAllocs {
    # The allocator's own event count, as the arm reports it. WebRequest with an explicit null proxy
    # for the same reason the probe below has one: the system proxy would fail every loopback call.
    param([string]$Url)
    try {
        $req = [System.Net.WebRequest]::Create($Url)
        $req.Proxy = $null
        $req.Timeout = 10000
        $resp = $req.GetResponse()
        $reader = New-Object System.IO.StreamReader($resp.GetResponseStream())
        try { $body = $reader.ReadToEnd() } finally { $reader.Dispose(); $resp.Close() }
    } catch { return $null }
    if ($body -match '"allocs"\s*:\s*(\d+)') { return [double]$Matches[1] }
    return $null
}

function Stop-Server {
    param($Server, [string]$Label)
    Stop-Process -Id $Server.Id -Force -ErrorAction SilentlyContinue
    try { $Server.WaitForExit(5000) | Out-Null } catch { }
    $Server.Refresh()
    # A survivor here is not a leak to ignore: the next arm would find the port already answering
    # and measure the wrong binary while reporting a clean comparison.
    if (-not $Server.HasExited) {
        throw "$Label server (pid $($Server.Id)) survived Stop-Process; refusing to continue"
    }
}

function Assert-ArmBanner {
    param([string]$Label, [string]$Banner, [int]$Port, [int]$ArmWorkers, [string]$ArmCell = '')
    # The banner is the arm's own statement of what it became: the port it bound, the worker count
    # the runtime actually has, and (for a cell arm) which response-header cell it is serving.
    # Checked rather than assumed, because the whole comparison is void if an arm is not the shape it
    # is labelled with.
    if ($Banner -notmatch "http://0\.0\.0\.0:$Port") {
        throw "$Label banner does not mention port ${Port}:`n$Banner"
    }
    # A cell arm that does not name its cell is not the cell it was asked to be, and one that names
    # another cell is a different experiment under this label. Both are refused before the load.
    if ($ArmCell) {
        if ($Banner -notmatch 'Variant:\s*(\w+)') {
            throw "$Label banner has no 'Variant:' line, so it cannot be the '$ArmCell' cell:`n$Banner"
        }
        if ($Matches[1] -ne $ArmCell) {
            throw "$Label banner reports variant '$($Matches[1])', but the label asked for '$ArmCell'"
        }
    }
    if ($ArmWorkers -gt 0 -and $Banner -notmatch "Workers     : $ArmWorkers \(") {
        throw "$Label banner does not report $ArmWorkers active workers:`n$Banner"
    }
    # For an inherit arm the count is the answer, not a check: what the runtime default resolved to
    # on this box, read from the arm's own banner rather than guessed from num_cpus. A missing count
    # would leave the row's Shape claiming "inherit" while nothing shows what it inherited.
    if ($Banner -notmatch 'Workers     : (\d+) \(') {
        throw "$Label banner does not report a worker count:`n$Banner"
    }
    return $Matches[1]
}

function Invoke-LoadArm {
    param(
        [Parameter(Mandatory)][string]$Name,
        [Parameter(Mandatory)][string]$Exe,
        [Parameter(Mandatory)][string]$Loadgen,
        [Parameter(Mandatory)][int]$Port,
        # A list, not one route: the generator is handed one --url per element and rotates its
        # schedule over them, so a list expresses a request mix. A single path is the one-element
        # case and behaves as before.
        [Parameter(Mandatory)][string[]]$Path,
        [Parameter(Mandatory)][string]$ExpectFile,
        [Parameter(Mandatory)][string]$OutDir,
        [Parameter(Mandatory)][double]$Rate,
        [Parameter(Mandatory)][int]$Duration,
        [Parameter(Mandatory)][int]$Connections,
        [int]$ArmWorkers = 0,
        [int]$ArmAffinity = 0,
        [int]$Rep = 1,
        [string]$FileTag = '',
        [string]$ProbeUrl = '',
        # The response-header cell this arm serves, as its own banner states it. Empty means the arm
        # has no cell: the shipped arm, the competitor arms and the null floor.
        [string]$ArmCell = '',
        # The arm is built with the allocator counter and must answer /__alloc both before and after
        # the load. The control build is measured with this off, which is what separates the
        # counter's own cost from the header effect the round is about.
        [switch]$ExpectAllocs
    )

    if ($ArmWorkers -gt 0) { $env:AETHER_WORKERS = "$ArmWorkers" } else { Remove-Item Env:AETHER_WORKERS -ErrorAction SilentlyContinue }
    $env:AETHER_PORT = "$Port"
    $env:AETHER_KEEP_ALIVE_TIMEOUT_SECS = '30'
    if ($ArmCell) { $env:AETHER_ARM_CELL = $ArmCell } else { Remove-Item Env:AETHER_ARM_CELL -ErrorAction SilentlyContinue }

    # Arm identity is the first thing to prove. The first A/B run here measured a leftover server
    # from an earlier run for all six arms, because the port was already answering when the next one
    # started: every row looked plausible and none of them described the binary named in it.
    if (-not (Test-PortFree -Port $Port)) {
        throw "port $Port is already answering before the $Name arm started - stop whatever holds it"
    }
    # -FileTag disambiguates evidence files that share an arm label and rep but differ in load shape.
    # Without it the 64-connection rep 1 overwrote the 8-connection rep 1, so a rejected row's own
    # lag and percentile text was gone by the time the matrix printed.
    $stem = if ($FileTag) { "$Name`_$FileTag`_$Rep" } else { "$Name`_$Rep" }
    $bannerFile = Join-Path $OutDir "$stem`_banner.txt"
    $errFile = Join-Path $OutDir "$stem`_stderr.txt"
    $server = Start-Process -FilePath $Exe -PassThru -WindowStyle Hidden `
        -RedirectStandardOutput $bannerFile -RedirectStandardError $errFile
    # Every failure from here to the kill used to leave the server running and the port held: a
    # banner that did not match the arm, or a port answering without our process, threw before the
    # explicit Stop-Server below. The next run's port guard made that loud, but the leak was still
    # ours. The finally is the only path that stops the server, so no exit can skip it.
    try {
        if (-not (Wait-Port -Port $Port -TimeoutSec 20)) {
            Write-Host ("  server banner was: {0}" -f (Get-Content $bannerFile -Raw -ErrorAction SilentlyContinue))
            Write-Host ("  server stderr was: {0}" -f (Get-Content $errFile -Raw -ErrorAction SilentlyContinue))
            throw "$Name server (pid $($server.Id)) never listened on $Port"
        }
        if ($server.HasExited) {
            throw "our $Name server (pid $($server.Id)) is gone but $Port answers - something else holds the port"
        }
        $banner = Get-Content $bannerFile -Raw -ErrorAction SilentlyContinue
        $bannerWorkers = Assert-ArmBanner -Label $Name -Banner $banner -Port $Port -ArmWorkers $ArmWorkers -ArmCell $ArmCell
        # The row quotes the arm's own statement, not the cell its label asked for: a binary that
        # ignores AETHER_ARM_CELL must not be recorded as the cell it was supposed to be.
        $bannerVariant = if ($banner -match 'Variant:\s*(\w+)') { $Matches[1] } else { 'n/a' }
        if ($ArmAffinity -gt 0) {
            $server.ProcessorAffinity = [IntPtr]$ArmAffinity
            $server.Refresh()
        }
        # Warm the CIM class before any sampled window: the first call in a session loads the
        # performance provider, and that cost would otherwise land inside the first rep's count.
        $null = Get-ContextSwitchSample -ProcessId $server.Id
        # The allocator baseline is read before the CPU snapshot, so the probe request's own work is
        # outside the row's cpu/req. A cell arm that cannot answer is refused here: an arm without
        # its instrument would otherwise be indistinguishable from the control build.
        $allocUrl = "http://127.0.0.1:$Port/__alloc"
        $allocsBefore = $null
        $allocsAfter = $null
        if ($ExpectAllocs) {
            $allocsBefore = Get-ArmAllocs -Url $allocUrl
            if ($null -eq $allocsBefore) {
                throw "$Name arm (cell $ArmCell) answered no /__alloc counter - the allocator instrument is not in this binary"
            }
        }
        $cpuBefore = $server.CPU
        $ctxBefore = Get-ContextSwitchSample -ProcessId $server.Id
        $loadFile = Join-Path $OutDir "$stem`_load.txt"
        Write-Host ("  {0} rep {1} [workers {2}, affinity {3}]: {4}/s x {5}s x {6} conns ..." -f
            $Name, $Rep, $(if ($ArmWorkers -gt 0) { $ArmWorkers } else { 'inherit' }),
            $(if ($ArmAffinity -gt 0) { $ArmAffinity } else { 'none' }), $Rate, $Duration, $Connections) -NoNewline
        # The box's own utilization across this rep: without it a rejected row proves only that the
        # offered load was not delivered, and nothing on the row says whether the machine was busy
        # while it ran. The warm-up query keeps the first CIM call's cost outside the sampled window.
        $null = Get-HostCpuSample
        $hostCpuBefore = Get-HostCpuSample
        # One --url per path: the generator rotates its schedule over the list (slot k sends path
        # k % n), so a list is a request mix both arms are offered in the same order.
        $genArgs = @()
        foreach ($p in $Path) { $genArgs += @('--url', ("http://127.0.0.1:{0}{1}" -f $Port, $p)) }
        $genArgs += @('--rate', "$Rate", '--duration', "$Duration", '--connections', "$Connections",
            '--expect-file', $ExpectFile)
        # Captured and written explicitly: `$out = & exe | Out-String` is the redirect here, because a
        # '>' inside the argument list would just be another argv item the generator then rejects.
        $gen = & $Loadgen @genArgs 2>&1 | Out-String
        $exit = $LASTEXITCODE
        $ctxAfter = Get-ContextSwitchSample -ProcessId $server.Id
        $hostCpuAfter = Get-HostCpuSample
        $hostCpu = Get-HostCpuPercent $hostCpuBefore $hostCpuAfter
        Set-Content -Path $loadFile -Value $gen -Encoding UTF8

        $server.Refresh()
        $cpuAfter = $server.CPU
        $peakRss = $server.PeakWorkingSet64
        # The allocator's final reading is taken after the CPU and RSS figures, so the probe request
        # cannot enter either. Between it and the baseline there is the load and nothing else; the
        # only allocations the read itself adds are its own framing, a handful against thousands.
        if ($ExpectAllocs) {
            $allocsAfter = Get-ArmAllocs -Url $allocUrl
            if ($null -eq $allocsAfter) {
                throw "$Name arm stopped answering /__alloc after the load - the counter cannot be read"
            }
        }
        # Optional, default off: an arm that exposes live counters is asked once, after the CPU and
        # RSS readings above so the probe request cannot enter either figure, and before the server
        # stops. A failed probe is written as the failure, not omitted - an absent file would read
        # as "this arm has no counters" and hide a probe that never ran.
        if ($ProbeUrl) {
            # WebRequest with an explicit null proxy: Windows PowerShell 5.1 sends
            # Invoke-WebRequest through the system proxy, and a proxy without a loopback bypass
            # fails every probe against 127.0.0.1 - a measurement that never ran, reported as a
            # refusal only after the whole round was spent.
            try {
                $req = [System.Net.WebRequest]::Create($ProbeUrl)
                $req.Proxy = $null
                $req.Timeout = 10000
                $resp = $req.GetResponse()
                $reader = New-Object System.IO.StreamReader($resp.GetResponseStream())
                try { $probeText = $reader.ReadToEnd() } finally { $reader.Dispose(); $resp.Close() }
            } catch {
                $probeText = ("probe failed: {0}" -f $_.Exception.Message)
            }
            Set-Content -Path (Join-Path $OutDir "$stem`_probe.txt") -Encoding UTF8 -Value $probeText
        }
    } finally {
        # Stopping by Id after our process already exited could hit a recycled pid, so an exited
        # arm is skipped rather than "stopped" again.
        if (-not $server.HasExited) { Stop-Server -Server $server -Label $Name }
    }

    # The raw counters, written beside the rep before the row that quotes them: cpu/req and peak_MB
    # are the two figures no generator output can corroborate, so the record is what the checker
    # re-derives them from - through the same functions the row was built with.
    $cpuSeconds = [double]$cpuAfter - [double]$cpuBefore
    $inv = [System.Globalization.CultureInfo]::InvariantCulture
    $ctxSwitches = $null
    if ($null -ne $ctxBefore -and $null -ne $ctxAfter) { $ctxSwitches = [double]$ctxAfter - [double]$ctxBefore }
    $counterLines = @(
        ("cpu_seconds={0}" -f $cpuSeconds.ToString('R', $inv)),
        ("peak_working_set_bytes={0}" -f ([double]$peakRss).ToString('R', $inv))
    )
    # Only written when both samples exist: an unreadable counter is reported by the column being
    # empty, not by a zero that would read as "the process was never scheduled away".
    if ($null -ne $ctxSwitches) {
        $counterLines += ("ctx_switches={0}" -f $ctxSwitches.ToString('R', $inv))
    }
    Set-Content -Path (Join-Path $OutDir "$stem`_counters.txt") -Encoding Ascii -Value $counterLines

    $allocsDelta = $null
    if ($null -ne $allocsBefore -and $null -ne $allocsAfter) {
        $allocsDelta = [double]$allocsAfter - [double]$allocsBefore
    }

    $text = Get-Content $loadFile -Raw -ErrorAction SilentlyContinue
    $row = [pscustomobject]@{
        Arm = $Name; Rep = $Rep; Exit = $exit
        # Wall clock at the end of the arm, so a self arm and the aether arm it calibrates can be
        # shown to sit close in time rather than assumed to.
        Utc = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
        Shape = ("w{0}/a{1}" -f $(if ($ArmWorkers -gt 0) { $ArmWorkers } else { 'inherit' }),
                                  $(if ($ArmAffinity -gt 0) { $ArmAffinity } else { 'none' }))
        Rps = 0.0; P50 = 0; P99 = 0; Completed = 0
        Failed = 0; Mismatch = 0
        UsCpu = 0.0; PeakRssMb = 0.0; Result = 'unreadable'; BannerWorkers = $bannerWorkers
        # The arm's own statement of its header cell ('n/a' for an arm with no cell), and the two
        # instrument columns. Allocs and AllocsPerReq stay empty unless the arm answered /__alloc;
        # CtxSwitch and CtxSwitchPerReq are this process' own thread switching across the rep.
        Variant = $bannerVariant
        Allocs = $allocsDelta; AllocsPerReq = $null
        CtxSwitch = $ctxSwitches; CtxSwitchPerReq = $null
        # Total box utilization over the rep, which includes this arm and this generator. It is a
        # context column, not an external-load counter and not a performance figure.
        HostCpu = $hostCpu
    }
    if ($text) {
        if ($text -match 'wall_s=[0-9.]+ achieved_rps=([0-9.]+)') { $row.Rps = [double]$Matches[1] }
        if ($text -match 'completed=(\d+)') { $row.Completed = [int]$Matches[1] }
        if ($text -match 'failed=(\d+)') { $row.Failed = [int]$Matches[1] }
        if ($text -match 'mismatch=(\d+)') { $row.Mismatch = [int]$Matches[1] }
        if ($text -match 'latency_us: p50=(\d+) p95=\d+ p99=(\d+)') {
            $row.P50 = [int]$Matches[1]; $row.P99 = [int]$Matches[2]
        }
        if ($text -match 'result: (\w[\w-]*)') { $row.Result = $Matches[1] }
        $row.UsCpu = Get-UsCpu -CpuSeconds $cpuSeconds -Completed $row.Completed
        $row.PeakRssMb = Get-RssMb -Bytes $peakRss
        # Both ratios are defined once, below, and the checker re-derives them through the same
        # functions. An empty denominator leaves the column empty rather than printing a zero.
        if ($null -ne $row.Allocs) {
            $row.AllocsPerReq = Get-AllocsPerReq -Allocs $row.Allocs -Completed $row.Completed
        }
        if ($null -ne $row.CtxSwitch) {
            $row.CtxSwitchPerReq = Get-CtxSwitchPerReq -Switches $row.CtxSwitch -Completed $row.Completed
        }
    }
    # Exit 0 with unparsed output is a parse failure, not a measurement: the row would carry rps=0 and
    # a mean of zero turns every delta printed from it into Infinity. Usability is both statements,
    # not the exit code alone: the generator's contract is exit 0 <=> "result: PASS", with 1 for FAIL
    # and 2 for NOT-DELIVERED, so an exit code that disagrees with the verdict cannot make a row good.
    $row | Add-Member -NotePropertyName Usable -NotePropertyValue ($exit -eq 0 -and $row.Result -eq 'PASS')
    # The allocator's two readings travel beside the rep: Allocs and AllocsPerReq have no generator
    # output behind them, so the checker re-derives both from this file instead of trusting the row.
    if ($ExpectAllocs -and $null -ne $allocsBefore -and $null -ne $allocsAfter) {
        Set-Content -Path (Join-Path $OutDir "$stem`_alloc.txt") -Encoding Ascii -Value @(
            ("allocs_before={0}" -f ([double]$allocsBefore).ToString('R', $inv)),
            ("allocs_after={0}" -f ([double]$allocsAfter).ToString('R', $inv)),
            ("completed={0}" -f $row.Completed)
        )
    }
    $allocNote = ''
    if ($null -ne $row.AllocsPerReq) { $allocNote = (" alloc={0}/req" -f ('{0:0.00}' -f $row.AllocsPerReq)) }
    Write-Host (" rps={0} p50={1}us p99={2}us cpu={3}us/req rss={4}MB exit={5} {6} box={7}{8}" -f
        $row.Rps, $row.P50, $row.P99, $row.UsCpu, $row.PeakRssMb, $row.Exit, $row.Result,
        $(if ($null -ne $row.HostCpu) { "$($row.HostCpu)%" } else { 'n/a' }), $allocNote)
    return $row
}

function Test-LoadShape {
    param([double]$Rate, [int]$Connections)
    # The generator's per-connection interval floors at 1 ms on Windows, so a rate that needs more
    # than that per connection cannot be offered at all — the run would under-deliver and look like
    # a server that cannot hold the rate.
    $perConnection = $Rate / $Connections
    if ($perConnection -gt 500) {
        Write-Host ("{0}/s over {1} connections is {2}/s per connection, above the generator's 500/s floor" -f
            $Rate, $Connections, [math]::Round($perConnection, 1)) -ForegroundColor Red
        Write-Host 'Raise -Connections, or lower -Rate.'
        return $false
    }
    return $true
}

# The two columns no evidence file otherwise carries. The driver records the raw counters it read
# (process CPU seconds across the arm, peak working set in bytes) beside every rep, and both tools
# derive the printed figures through these functions rather than each keeping a copy of the formula:
# a second derivation would be a second definition of a column the certified table prints.
function Get-UsCpu {
    param([double]$CpuSeconds, [int]$Completed)
    if ($Completed -le 0) { return 0.0 }
    return [math]::Round($CpuSeconds * 1e6 / $Completed, 1)
}

function Get-RssMb {
    param([double]$Bytes)
    return [math]::Round($Bytes / 1MB, 1)
}

# The two instrument ratios, defined here once so the driver and the checker cannot disagree about
# what a row's AllocsPerReq or CtxSwitchPerReq means. Three decimals: the counts are integers and
# the denominator is thousands of requests, so the ratio's own resolution is around 0.001.
function Get-AllocsPerReq {
    param([double]$Allocs, [int]$Completed)
    if ($Completed -le 0) { return $null }
    return [math]::Round($Allocs / $Completed, 3)
}

function Get-CtxSwitchPerReq {
    param([double]$Switches, [int]$Completed)
    if ($Completed -le 0) { return $null }
    return [math]::Round($Switches / $Completed, 3)
}

# One definition in this repository: the middle value for an odd count, the mean of the two middle
# values for an even one. The acceptance rule admits four usable reps out of five, so an even count
# is reachable - and a second, differently-defined "median" would then print another number for the
# same rows. check_arms_run.ps1 uses this function rather than its own copy.
function Get-Median {
    param($Values)
    $v = @($Values | ForEach-Object { [double]$_ } | Sort-Object)
    if ($v.Count -eq 0) { return $null }
    $mid = [int][math]::Floor($v.Count / 2)
    if ($v.Count % 2 -eq 1) { return $v[$mid] }
    return ($v[$mid - 1] + $v[$mid]) / 2.0
}

# The arm summary tables read microseconds and usually an integer, so they round for display.
function Get-ArmMedian {
    param($Rows, [string]$Property)
    $m = Get-Median -Values @($Rows | ForEach-Object { $_.$Property })
    if ($null -eq $m) { return $null }
    [math]::Round($m, 1)
}
