#Requires -Version 5.1
<#
.SYNOPSIS
    Builds an Aether binary with profile-guided optimisation (PGO) on this Windows/MSVC toolchain.

.DESCRIPTION
    PGO is three passes over the same source, and this script is the driver for all three:

      1. generate - build with -Cprofile-generate. The binary is instrumented: it counts which
                    branches it actually takes and writes that into *.profraw files.
      2. run      - YOU run that binary doing the work you want optimised. The script cannot do
                    this for you: the profile is only worth what the run was worth.
      3. merge    - llvm-profdata turns the *.profraw files into one merged.profdata.
      4. use      - build again with -Cprofile-use. This binary is the PGO artifact.

    Three properties of this toolchain that the steps below encode, each verified on rustc 1.98.1
    / MSVC on 2026-10-25:

      * The *.profraw file is written when the instrumented process EXITS NORMALLY. A process
        killed with `taskkill /F` (or `Stop-Process -Force`) writes nothing at all - measured:
        force-kill produced 0 files, natural exit produced 1. Stop a trained server with Ctrl+C
        so its graceful-shutdown path returns from main. `merge` refuses with exit 2 when the
        directory holds nothing, which is the usual sign that this is what happened.
      * RUSTFLAGS applies to build scripts as well as to the crate, so a generate pass also leaves
        profraw files from `build.rs` runs. `merge -sparse` folds them in harmlessly; the functions
        they describe are not in the final binary and are ignored.
      * A flag rustc does not know in RUSTFLAGS makes cargo fail before it compiles anything, at
        its target-information query. Only stable -C flags appear here, and adding a -Z one will
        produce that confusing error rather than a build.

    What this script never does: measure. It produces two binaries and tells you how to compare
    them. The comparison is release-vs-release, same work, repeated, in one session, on the owner's
    machine.

.PARAMETER Action
    generate | merge | use | status.

.PARAMETER Bin
    The cargo bin target to build. basic_api is the pinned-one-core ceiling server (it calls
    AetherApp::run, so AETHER_WORKERS applies to it).

.PARAMETER Package
    The cargo package that owns $Bin, passed as -p. Needed for any bin outside the workspace's
    default-members (examples): sched_compare lives in aether-benchmarks.

.PARAMETER CountersPerSite
    Value-profile counters LLVM allocates per instrumentation site, passed as
    -Cllvm-args=-vp-counters-per-site=n. The default is not enough here: the instrumented
    sched_compare run printed "LLVM Profile Warning: Unable to track new values: Running out of
    static counters" twelve times, i.e. part of the profile was never recorded. 64 is the value
    this script asks for; raise it if that warning still appears, and note that a bigger budget
    makes the instrumented binary and the *.profraw files larger, not the final one.

.PARAMETER TargetBase
    Where the three build directories live. Separate --target-dir values keep the PGO artifacts out
    of target/release, so a plain release build is never silently an instrumented one.

.EXAMPLE
    .\framework\tools\pgo.ps1 -Action generate
    # then: run framework\target\pgo-gen\release\basic_api.exe under the load you want trained on,
    # stop it with Ctrl+C, then:
    .\framework\tools\pgo.ps1 -Action merge
    .\framework\tools\pgo.ps1 -Action use

.EXAMPLE
    .\framework\tools\pgo.ps1 -Action status
    # reports the toolchain piece, the profraw count, and which artifacts exist yet.
#>
[CmdletBinding()]
param(
    [ValidateSet('generate', 'merge', 'use', 'status')]
    [string]$Action = 'status',
    [string]$Bin = 'basic_api',
    [string]$Package = '',
    [int]$CountersPerSite = 64,
    [string]$TargetBase = ''
)

$ErrorActionPreference = 'Stop'

$FrameworkDir = Split-Path -Parent $PSScriptRoot
# The workspace's default-members is `examples`, so a bin from another package needs -p or cargo
# answers "no bin target found" for a target that does exist.
$select = @('--bin', $Bin)
if ($Package) { $select = @('-p', $Package, '--bin', $Bin) }
if (-not $TargetBase) { $TargetBase = Join-Path $FrameworkDir 'target' }
$ProfileDir = Join-Path $TargetBase 'pgo-profile'
$MergedProfile = Join-Path $ProfileDir 'merged.profdata'
$TargetGen = Join-Path $TargetBase 'pgo-gen'
$TargetUse = Join-Path $TargetBase 'pgo-use'
$TargetPlain = Join-Path $TargetBase 'pgo-base'

function Find-LlvmProfdata {
    $sysroot = (& rustc --print sysroot).Trim()
    $hostTriple = (& rustc -vV | Where-Object { $_ -like 'host:*' }) -replace 'host:\s*', ''
    return (Join-Path $sysroot "lib\rustlib\$hostTriple\bin\llvm-profdata.exe")
}

function Get-ProfrawFiles {
    if (-not (Test-Path $ProfileDir)) { return @() }
    return @(Get-ChildItem -Path $ProfileDir -Filter '*.profraw' -File -ErrorAction SilentlyContinue)
}

function Write-NextStep {
    $profdata = Find-LlvmProfdata
    if (-not (Test-Path $profdata)) {
        Write-Host "llvm-profdata : MISSING  -> rustup component add llvm-tools-preview" -ForegroundColor Red
    }
    else {
        Write-Host "llvm-profdata : $profdata"
    }
    $files = Get-ProfrawFiles
    Write-Host ("profraw files   : {0} in {1}" -f $files.Count, $ProfileDir)
    if (Test-Path $MergedProfile) {
        Write-Host ("merged profile  : {0} ({1} KiB)" -f $MergedProfile,
            [int]((Get-Item $MergedProfile).Length / 1KB))
    }
    else { Write-Host 'merged profile  : not created yet' }
    foreach ($pair in @(@('instrumented', $TargetGen), @('pgo', $TargetUse), @('plain base', $TargetPlain))) {
        $exe = Join-Path $pair[1] "release\$Bin.exe"
        if (Test-Path $exe) { Write-Host ("{0,-15}: {1}" -f $pair[0], $exe) }
    }
}

switch ($Action) {
    'status' {
        Write-NextStep
        exit 0
    }

    'generate' {
        $profdata = Find-LlvmProfdata
        if (-not (Test-Path $profdata)) {
            Write-Host "llvm-profdata.exe is not in this toolchain: $profdata" -ForegroundColor Red
            Write-Host 'Install it with: rustup component add llvm-tools-preview' -ForegroundColor Red
            exit 2
        }
        New-Item -ItemType Directory -Force -Path $ProfileDir | Out-Null
        # A stale profile from an earlier training run would be merged into this one and describe
        # work the current source may not even contain.
        $stale = Get-ProfrawFiles
        if ($stale.Count -gt 0) {
            Write-Host ("removing {0} profraw file(s) from a previous pass" -f $stale.Count)
            Remove-Item -Path ($stale | ForEach-Object { $_.FullName }) -Force
        }
        $env:RUSTFLAGS = "-Cprofile-generate=$ProfileDir -Cllvm-args=-vp-counters-per-site=$CountersPerSite"
        Push-Location $FrameworkDir
        try { & cargo build --release @select --target-dir $TargetGen }
        finally { Pop-Location }
        if ($LASTEXITCODE -ne 0) { Write-Host 'instrumented build failed' -ForegroundColor Red; exit 3 }
        Write-Host ''
        Write-Host ("instrumented binary : {0}" -f (Join-Path $TargetGen "release\$Bin.exe"))
        Write-Host 'now run it doing the real work, and stop it with Ctrl+C - a force-kill writes no profile.'
        Write-Host 'then: pgo.ps1 -Action merge'
        exit 0
    }

    'merge' {
        $profdata = Find-LlvmProfdata
        if (-not (Test-Path $profdata)) {
            Write-Host "llvm-profdata.exe is not in this toolchain: $profdata" -ForegroundColor Red
            exit 2
        }
        $files = Get-ProfrawFiles
        if ($files.Count -eq 0) {
            Write-Host "no *.profraw in $ProfileDir" -ForegroundColor Red
            Write-Host 'Either the instrumented binary never ran, or it was killed instead of exiting.'
            Write-Host 'A process terminated with taskkill /F or Stop-Process -Force never flushes its counters.'
            exit 2
        }
        $mergeArgs = @('merge', '-o', $MergedProfile, '-sparse') + ($files | ForEach-Object { $_.FullName })
        & $profdata @mergeArgs
        if ($LASTEXITCODE -ne 0) { Write-Host 'llvm-profdata merge failed' -ForegroundColor Red; exit 3 }
        Write-Host ("merged {0} file(s) -> {1}" -f $files.Count, $MergedProfile)
        Write-Host 'next: pgo.ps1 -Action use'
        exit 0
    }

    'use' {
        if (-not (Test-Path $MergedProfile)) {
            Write-Host "no merged profile at $MergedProfile - run -Action merge first" -ForegroundColor Red
            exit 2
        }
        $env:RUSTFLAGS = "-Cprofile-use=$MergedProfile"
        Push-Location $FrameworkDir
        try { & cargo build --release @select --target-dir $TargetUse }
        finally { Pop-Location }
        if ($LASTEXITCODE -ne 0) { Write-Host 'PGO build failed' -ForegroundColor Red; exit 3 }
        Write-Host ''
        Write-Host ("PGO binary      : {0}" -f (Join-Path $TargetUse "release\$Bin.exe"))
        Write-Host 'Build the arm to compare it against, with no RUSTFLAGS at all:'
        $plainSelect = ($select -join ' ')
        Write-Host "  (Remove-Item Env:RUSTFLAGS -ErrorAction SilentlyContinue); cargo build --release $plainSelect --target-dir $TargetPlain"
        Write-Host ''
        Write-Host 'The comparison is yours to run: release vs release, same request shape, pinned cores,'
        Write-Host 'repeated in one session. Keep PGO only at >=3% rps or >=3% us-CPU/request.'
        Write-Host 'This script reports no throughput number.'
        exit 0
    }
}
