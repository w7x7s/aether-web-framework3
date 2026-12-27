#Requires -Version 5.1
$ErrorActionPreference = 'Stop'

$RepositoryRoot = (Resolve-Path (Join-Path $PSScriptRoot '..\..')).Path
$DevScript = Join-Path $RepositoryRoot 'tools\dev.ps1'
$tokens = $null
$parseErrors = $null
$ast = [System.Management.Automation.Language.Parser]::ParseFile(
    $DevScript,
    [ref]$tokens,
    [ref]$parseErrors
)
if ($parseErrors.Count -gt 0) {
    throw "dev.ps1 parse failed: $($parseErrors -join [Environment]::NewLine)"
}

foreach ($functionName in @('Get-SourceSnapshot', 'Get-ChangedPaths')) {
    $functionAst = $ast.Find(
        {
            param($node)
            $node -is [System.Management.Automation.Language.FunctionDefinitionAst] -and
                $node.Name -eq $functionName
        },
        $true
    )
    if (-not $functionAst) {
        throw "Function not found in dev.ps1: $functionName"
    }
    Invoke-Expression $functionAst.Extent.Text
}

$fixture = Join-Path $env:TEMP ('aether-dev-loop-fixture-' + [guid]::NewGuid().ToString('N'))
try {
    New-Item -ItemType Directory -Path (Join-Path $fixture 'core\src') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $fixture 'core\target') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $fixture 'core\.git') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $fixture 'target') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $fixture 'docs') -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $fixture 'tools') -Force | Out-Null

    foreach ($relativePath in @(
        'Cargo.toml',
        'Cargo.lock',
        'notes.md',
        'core\Cargo.toml',
        'core\src\lib.rs',
        'core\target\generated.rs',
        'core\.git\config.toml',
        'target\generated.rs',
        'docs\readme.rs',
        'tools\tool.rs'
    )) {
        $path = Join-Path $fixture $relativePath
        Set-Content -LiteralPath $path -Value 'fixture'
    }

    $before = Get-SourceSnapshot $fixture
    foreach ($relativePath in @(
        'Cargo.toml',
        'Cargo.lock',
        'core\Cargo.toml',
        'core\src\lib.rs'
    )) {
        if (-not $before.ContainsKey((Join-Path $fixture $relativePath))) {
            throw "Expected source path missing: $relativePath"
        }
    }
    foreach ($relativePath in @(
        'notes.md',
        'target\generated.rs',
        'core\target\generated.rs',
        'core\.git\config.toml',
        'docs\readme.rs',
        'tools\tool.rs'
    )) {
        if ($before.ContainsKey((Join-Path $fixture $relativePath))) {
            throw "Ignored path was included: $relativePath"
        }
    }

    $addedPath = Join-Path $fixture 'core\src\added.rs'
    Set-Content -LiteralPath $addedPath -Value 'new source'
    $afterAdd = Get-SourceSnapshot $fixture
    if (@(Get-ChangedPaths $before $afterAdd) -notcontains $addedPath) {
        throw 'Added source file was not detected.'
    }

    Set-Content -LiteralPath $addedPath -Value 'changed source content'
    $afterEdit = Get-SourceSnapshot $fixture
    if (@(Get-ChangedPaths $afterAdd $afterEdit) -notcontains $addedPath) {
        throw 'Edited source file was not detected.'
    }

    Remove-Item -LiteralPath $addedPath
    $afterDelete = Get-SourceSnapshot $fixture
    if (@(Get-ChangedPaths $afterEdit $afterDelete) -notcontains $addedPath) {
        throw 'Deleted source file was not detected.'
    }
}
finally {
    if (Test-Path -LiteralPath $fixture) {
        Remove-Item -LiteralPath $fixture -Recurse -Force
    }
}

Write-Host 'PASS dev-loop-snapshot-fixtures'
