#Requires -Version 5.1
<#
.SYNOPSIS
    Small feature-matrix regression gate for Aether.

.DESCRIPTION
    Verifies the two supported build shapes and the feature graph:
      - lean: default build (no optional features)
      - full: --all-features

    For each shape it runs cargo check, clippy (-D warnings) and tests (scoped).
    It also runs build_features.ps1 -Gate for defaults and for -Features full.

    Exits non-zero on the first failure.

.EXAMPLE
    powershell -ExecutionPolicy Bypass -File framework/tools/feature_matrix_gate.ps1
#>
[CmdletBinding()]
param()

$ErrorActionPreference = 'Stop'
$FrameworkRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$RepoRoot = (Resolve-Path (Join-Path $FrameworkRoot '..')).Path
$BuildFeatures = Join-Path $PSScriptRoot 'build_features.ps1'

function Invoke-Step {
    param(
        [string]$Name,
        [scriptblock]$Command
    )
    Write-Host ""
    Write-Host "==> $Name" -ForegroundColor Cyan
    & $Command
    if ($LASTEXITCODE -ne 0) {
        throw "FAILED ($LASTEXITCODE): $Name"
    }
}

Push-Location $FrameworkRoot
try {
    # Feature-graph gate (resolved graph, not source-text guesses).
    Invoke-Step "build_features.ps1 -Gate (defaults / lean)" {
        & powershell -NoProfile -ExecutionPolicy Bypass -File $BuildFeatures -Gate
    }
    Invoke-Step "build_features.ps1 -Features full -Gate" {
        & powershell -NoProfile -ExecutionPolicy Bypass -File $BuildFeatures -Features full -Gate
    }

    # Lean (no default features): the web-essential build must stay healthy.
    Invoke-Step "cargo check -p aether --no-default-features" {
        & cargo check -p aether --no-default-features
    }
    Invoke-Step "cargo check -p aether-middleware --no-default-features" {
        & cargo check -p aether-middleware --no-default-features
    }
    Invoke-Step "cargo clippy -p aether --no-default-features --all-targets -- -D warnings" {
        & cargo clippy -p aether --no-default-features --all-targets -- -D warnings
    }
    Invoke-Step "cargo clippy -p aether-middleware --no-default-features --all-targets -- -D warnings" {
        & cargo clippy -p aether-middleware --no-default-features --all-targets -- -D warnings
    }
    Invoke-Step "cargo test -p aether --no-default-features" {
        & cargo test -p aether --no-default-features
    }
    Invoke-Step "cargo test -p aether-middleware --no-default-features" {
        & cargo test -p aether-middleware --no-default-features
    }

    # Full: everything enabled (the shape used by tests/benchmarks/examples/full CI).
    Invoke-Step "cargo check --workspace --all-features --all-targets" {
        & cargo check --workspace --all-features --all-targets
    }
    Invoke-Step "cargo clippy --workspace --all-features --all-targets -- -D warnings" {
        & cargo clippy --workspace --all-features --all-targets -- -D warnings
    }
    Invoke-Step "cargo test --workspace --all-features" {
        & cargo test --workspace --all-features
    }

    Write-Host ""
    Write-Host "FEATURE MATRIX GATE PASS (lean + full)" -ForegroundColor Green
}
finally {
    Pop-Location
}
