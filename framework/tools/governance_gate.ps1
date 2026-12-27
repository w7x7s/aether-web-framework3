#Requires -Version 5.1
<#
.SYNOPSIS
    Regenerates the gate logs and runs the three documentation gates.

.DESCRIPTION
    count_check.py compares printed figures with the last real run, so its inputs must be
    fresh. This tool first runs cargo test and writes target/gates/tests.log, then runs
    cite_check.py and evidence_check.py into their own logs, then runs count_check.py.
    It fails on the first non-zero exit and prints each gate's exit code.

    It does not commit, push, or change project files; only the target/gates logs are written.

.EXAMPLE
    powershell -NoProfile -ExecutionPolicy Bypass -File framework/tools/governance_gate.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$FrameworkRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$RepoRoot = (Resolve-Path (Join-Path $FrameworkRoot '..')).Path
$GatesDir = Join-Path $RepoRoot 'target\gates'
New-Item -ItemType Directory -Force -Path $GatesDir | Out-Null

function Invoke-Gate {
    param([string]$Name, [string]$Command)
    Write-Host ""
    Write-Host "==> $Name" -ForegroundColor Cyan
    $global:LASTEXITCODE = 0
    cmd /c $Command
    $code = $LASTEXITCODE
    if ($code -ne 0) {
        Write-Host "$Name FAILED (exit $code)" -ForegroundColor Red
        exit $code
    }
    Write-Host "$Name passed" -ForegroundColor Green
}

Push-Location $RepoRoot
try {
    Invoke-Gate 'cargo test --workspace (fresh target/gates/tests.log)' `
        'cargo test --workspace --manifest-path framework\Cargo.toml > target\gates\tests.log 2>&1'
    Invoke-Gate 'cite_check.py' `
        'python -B .project-governance\tools\cite_check.py > target\gates\cite.log 2>&1'
    Invoke-Gate 'evidence_check.py' `
        'python -B .project-governance\tools\evidence_check.py > target\gates\evidence.log 2>&1'
    Invoke-Gate 'count_check.py (against the fresh logs)' `
        'python -B .project-governance\tools\count_check.py'
}
finally {
    Pop-Location
}

Write-Host ""
Write-Host 'GOVERNANCE GATE PASS' -ForegroundColor Green
