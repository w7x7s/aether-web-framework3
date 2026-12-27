#Requires -Version 5.1
<#
.SYNOPSIS
    Shows which optional components a build compiles, and which feature allows each one.

.DESCRIPTION
    Aether's heavy components are Cargo features that are off by default: TLS, HTTP/2,
    WebSocket, security (JWT/CSRF/sessions), compression and OpenAPI. This tool reads the
    resolved dependency graph Cargo actually selected (never a guess from source text) and,
    for each optional component, answers:

      - is it in this build?
      - is it there because of the feature that is supposed to allow it?

    With -Gate it fails when a component is built without its gating feature, or when a
    selected gating feature does not actually bring its component in.

.EXAMPLE
    .\tools\build_features.ps1
    The default (lean) build: every optional component must report "not built".

.EXAMPLE
    .\tools\build_features.ps1 -Features full
    The full build: every optional component reports BUILT via its own feature.

.EXAMPLE
    .\tools\build_features.ps1 -Gate
    Exit 1 if the default build contains an optional component.
#>
[CmdletBinding()]
param(
    [string]$Package = 'aether',

    # Features to resolve, exactly as `cargo build --features` would take them.
    [string[]]$Features = @(),

    # Fail when a component is built without its gating feature, or a gating feature is
    # selected but its component is missing.
    [switch]$Gate
)

$ErrorActionPreference = 'Stop'
$WorkspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path

# The optional components and the one feature allowed to bring each of them in. Kept here
# (not derived from Cargo.toml) so the contract is one reviewable list: adding a dependency
# does not silently widen what the default build may contain.
$Components = [ordered]@{
    'rustls'           = 'tls'
    'tokio-rustls'     = 'tls'
    'rustls-pemfile'   = 'tls'
    'x509-parser'      = 'tls'
    'h2'               = 'http2'
    'flate2'           = 'compression'
    'brotli'           = 'compression'
    'aether-websocket' = 'websocket'
    'aether-security'  = 'security'
    'aether-openapi'   = 'openapi'
}

# Native stderr must not become a terminating error: `cargo tree -i <crate>` reports an
# absent crate on stderr, and "absent" is a normal answer here.
function Invoke-CargoTree {
    param([string[]]$Arguments)

    $previous = $ErrorActionPreference
    $ErrorActionPreference = 'Continue'
    try {
        $lines = @(& cargo tree @Arguments 2>$null)
        if ($LASTEXITCODE -ne 0) { return @() }
        return ,$lines
    }
    finally {
        $ErrorActionPreference = $previous
    }
}

# The set of features Cargo will actually resolve: the package defaults plus whatever was
# requested, expanded through the feature graph (so `full` counts as all of its members).
function Get-SelectedFeatures {
    param($PackageMeta, [string[]]$Requested)

    $selected = [System.Collections.Generic.HashSet[string]]::new()
    $queue = [System.Collections.Generic.Queue[string]]::new()
    foreach ($name in (@($PackageMeta.features.default) + $Requested)) {
        if ($name) { $queue.Enqueue($name) }
    }
    $known = @($PackageMeta.features.PSObject.Properties.Name)
    while ($queue.Count -gt 0) {
        $name = $queue.Dequeue()
        if (-not $selected.Add($name)) { continue }
        if ($known -contains $name) {
            foreach ($member in $PackageMeta.features.$name) {
                # `dep:foo` entries are dependency activations, not feature names.
                if ($member -and -not $member.StartsWith('dep:')) { $queue.Enqueue($member) }
            }
        }
    }
    return ,$selected
}

Push-Location $WorkspaceRoot
try {
    $metadata = (& cargo metadata --no-deps --format-version 1 2>$null) | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'cargo metadata failed' }
    $packageMeta = $metadata.packages | Where-Object { $_.name -eq $Package } | Select-Object -First 1
    if (-not $packageMeta) { throw "no package named '$Package' in this workspace" }

    $selected = Get-SelectedFeatures -PackageMeta $packageMeta -Requested $Features
    $featureArgs = @()
    if ($Features.Count -gt 0) { $featureArgs = @('--features', ($Features -join ',')) }

    $requested = if ($Features.Count -gt 0) { $Features -join ',' } else { '(defaults)' }
    "package : $Package"
    "features: $requested"
    ''
    '{0,-17} {1,-12} {2,-10} {3}' -f 'component', 'gate', 'state', 'cause'
    '-' * 78

    $violations = @()
    foreach ($component in $Components.Keys) {
        $gateFeature = $Components[$component]
        $treeArgs = @('-p', $Package) + $featureArgs + @('-e', 'normal', '-i', $component)
        $inBuild = (Invoke-CargoTree -Arguments $treeArgs).Count -gt 0
        # Attribute a present component by asking whether its own gate alone pulls it in,
        # never by assuming the declared mapping is what happened.
        $fromOwnGate = $false
        if ($inBuild) {
            $gateArgs = @(
                '-p', $Package, '--no-default-features', '--features', $gateFeature,
                '-e', 'normal', '-i', $component
            )
            $fromOwnGate = (Invoke-CargoTree -Arguments $gateArgs).Count -gt 0
        }
        $expected = $selected.Contains($gateFeature)
        $state = if ($inBuild) { 'BUILT' } else { 'not built' }
        $cause = if (-not $inBuild) {
            ''
        } elseif ($fromOwnGate) {
            $gateFeature
        } else {
            'UNEXPECTED path (not from its gate)'
        }
        '{0,-17} {1,-12} {2,-10} {3}' -f $component, $gateFeature, $state, $cause

        if ($Gate -and $inBuild -and -not $expected) {
            $violations += "$component is built but '$gateFeature' is not selected"
        }
        if ($Gate -and $expected -and -not $inBuild) {
            $violations += "$component is missing although '$gateFeature' is selected"
        }
    }

    ''
    if ($violations.Count -gt 0) {
        foreach ($violation in $violations) { "GATE FAIL: $violation" }
        exit 1
    }
    if ($Gate) { 'GATE PASS: the resolved graph matches the selected features' }
}
finally {
    Pop-Location
}
