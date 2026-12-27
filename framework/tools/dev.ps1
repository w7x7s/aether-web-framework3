#Requires -Version 5.1
[CmdletBinding()]
param(
    [ValidateSet('dev', 'release-fast')]
    [string]$BuildProfile = 'dev',

    [string]$Package = 'aether-examples',
    [string]$Binary = 'basic_api',

    [ValidateRange(1, 65535)]
    [int]$Port = 3000,

    [ValidateRange(100, 10000)]
    [int]$PollMilliseconds = 500,

    [switch]$BuildOnly,

    [switch]$Open,

    [switch]$LiveReload,

    [ValidateRange(1, 65535)]
    [int]$LiveReloadPort = 35729,

    [switch]$Audit
)

$ErrorActionPreference = 'Stop'
$WorkspaceRoot = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$ExecutableName = if ($env:OS -eq 'Windows_NT') { "$Binary.exe" } else { $Binary }
$TargetProfileDirectory = if ($BuildProfile -eq 'dev') { 'debug' } else { $BuildProfile }
$ExecutablePath = Join-Path $WorkspaceRoot "target\$TargetProfileDirectory\$ExecutableName"
$HadPortOverride = Test-Path Env:AETHER_PORT
$PreviousPort = $env:AETHER_PORT
$ServerProcess = $null
$BrowserOpened = $false
$LiveReloadState = $null
$LiveReloadServer = $null

function Get-SourceSnapshot {
    param([string]$Root)

    $snapshot = @{}
    foreach ($path in [IO.Directory]::EnumerateFiles($Root, '*', [IO.SearchOption]::TopDirectoryOnly)) {
        if ([IO.Path]::GetFileName($path) -in @('Cargo.toml', 'Cargo.lock')) {
            $file = [IO.FileInfo]$path
            $snapshot[$path] = '{0}:{1}' -f $file.Length, $file.LastWriteTimeUtc.Ticks
        }
    }

    foreach ($packagePath in [IO.Directory]::EnumerateDirectories($Root)) {
        if ([IO.Path]::GetFileName($packagePath) -in @('target', 'docs', 'tools')) {
            continue
        }

        foreach ($path in [IO.Directory]::EnumerateFiles($packagePath, '*', [IO.SearchOption]::AllDirectories)) {
            if (
                [IO.Path]::GetExtension($path) -in @('.rs', '.toml', '.lock') -and
                $path -notmatch '[\\/](target|\.git)[\\/]'
            ) {
                $file = [IO.FileInfo]$path
                $snapshot[$path] = '{0}:{1}' -f $file.Length, $file.LastWriteTimeUtc.Ticks
            }
        }
    }

    return ,$snapshot
}

function Get-ChangedPaths {
    param(
        [hashtable]$Before,
        [hashtable]$After
    )

    $changed = @()
    foreach ($path in $Before.Keys) {
        if (-not $After.ContainsKey($path) -or $Before[$path] -ne $After[$path]) {
            $changed += $path
        }
    }
    foreach ($path in $After.Keys) {
        if (-not $Before.ContainsKey($path)) {
            $changed += $path
        }
    }
    return ,($changed | Sort-Object -Unique)
}

function Invoke-ProjectBuild {
    Write-Host "`nBuilding $Package / $Binary ($BuildProfile)..."

    $cargo = Get-Command cargo -CommandType Application -ErrorAction Stop
    $process = New-Object System.Diagnostics.Process
    $process.StartInfo.FileName = $cargo.Source
    $process.StartInfo.Arguments = 'build --profile "{0}" -p "{1}" --bin "{2}"' -f `
        $BuildProfile, $Package, $Binary
    $process.StartInfo.WorkingDirectory = $WorkspaceRoot
    $process.StartInfo.UseShellExecute = $false
    $process.StartInfo.CreateNoWindow = $true
    $process.StartInfo.RedirectStandardOutput = $true
    $process.StartInfo.RedirectStandardError = $true

    try {
        if (-not $process.Start()) {
            throw 'Could not start cargo.'
        }
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        while (-not $process.WaitForExit(1000)) {
            Write-Host -NoNewline '.'
        }
        $process.WaitForExit()
        if (-not [string]::IsNullOrWhiteSpace($stdout.Result)) {
            Write-Host $stdout.Result.TrimEnd()
        }
        if (-not [string]::IsNullOrWhiteSpace($stderr.Result)) {
            Write-Host $stderr.Result.TrimEnd()
        }
        $buildExitCode = $process.ExitCode
    }
    finally {
        $process.Dispose()
    }
    return ($buildExitCode -eq 0)
}

function Open-ProjectBrowser {
    param([int]$BrowserPort)
    if ($script:BrowserOpened) {
        return
    }
    $url = "http://127.0.0.1:$BrowserPort/"
    try {
        Start-Process $url | Out-Null
        $script:BrowserOpened = $true
        Write-Host "Opened $url"
    }
    catch {
        Write-Warning "Could not open browser for ${url}: $($_.Exception.Message)"
    }
}

function Start-LiveReloadServer {
    param([int]$ListenPort)

    $state = [hashtable]::Synchronized(@{
        Token   = [guid]::NewGuid().ToString()
        Running = $true
        Port    = $ListenPort
    })
    $listener = [System.Net.HttpListener]::new()
    $prefix = "http://127.0.0.1:$ListenPort/"
    $listener.Prefixes.Add($prefix)
    $listener.Start()

    $runspace = [runspacefactory]::CreateRunspace()
    $runspace.Open()
    $runspace.SessionStateProxy.SetVariable('state', $state)
    $runspace.SessionStateProxy.SetVariable('listener', $listener)
    $ps = [powershell]::Create()
    $ps.Runspace = $runspace
    [void]$ps.AddScript({
        while ($state.Running -and $listener.IsListening) {
            try {
                $context = $listener.GetContext()
            }
            catch {
                break
            }
            try {
                $req = $context.Request
                $res = $context.Response
                $path = $req.Url.AbsolutePath
                $res.Headers.Add('Access-Control-Allow-Origin', '*')
                $res.Headers.Add('Cache-Control', 'no-store')
                if ($path -eq '/reload-token') {
                    $body = [System.Text.Encoding]::UTF8.GetBytes($state.Token)
                    $res.ContentType = 'text/plain; charset=utf-8'
                    $res.OutputStream.Write($body, 0, $body.Length)
                }
                elseif ($path -eq '/livereload.js') {
                    $port = $state.Port
                    $js = "(function(){var token=null;var url='http://127.0.0.1:" + $port + "/reload-token';async function poll(){try{var r=await fetch(url,{cache:'no-store'});var t=await r.text();if(token===null){token=t;}else if(t!==token){location.reload();return;}}catch(e){}setTimeout(poll,1000);}poll();})();"
                    $body = [System.Text.Encoding]::UTF8.GetBytes($js)
                    $res.ContentType = 'application/javascript; charset=utf-8'
                    $res.OutputStream.Write($body, 0, $body.Length)
                }
                else {
                    $msg = [System.Text.Encoding]::UTF8.GetBytes('aether dev live-reload')
                    $res.ContentType = 'text/plain; charset=utf-8'
                    $res.OutputStream.Write($msg, 0, $msg.Length)
                }
                $res.OutputStream.Close()
            }
            catch {
                try { $context.Response.Abort() } catch {}
            }
        }
    })
    $handle = $ps.BeginInvoke()

    Write-Host "Live reload: http://127.0.0.1:$ListenPort/livereload.js (add to your dev HTML)"
    return [pscustomobject]@{
        State    = $state
        Listener = $listener
        PowerShell = $ps
        Handle   = $handle
        Runspace = $runspace
    }
}

function Stop-LiveReloadServer {
    param($Server)
    if ($null -eq $Server) { return }
    try { $Server.State.Running = $false } catch {}
    try { $Server.Listener.Stop() } catch {}
    try { $Server.Listener.Close() } catch {}
    try { [void]$Server.PowerShell.EndInvoke($Server.Handle) } catch {}
    try { $Server.PowerShell.Dispose() } catch {}
    try { $Server.Runspace.Close() } catch {}
    try { $Server.Runspace.Dispose() } catch {}
}

function Publish-LiveReload {
    param($State)
    if ($null -ne $State) {
        $State.Token = [guid]::NewGuid().ToString()
    }
}

function Start-ProjectServer {
    if (-not (Test-Path -LiteralPath $ExecutablePath -PathType Leaf)) {
        throw "Build succeeded but executable was not found: $ExecutablePath"
    }
    Write-Host "`nStarting $Binary on port $Port. Press Ctrl+C to stop."
    $process = Start-Process -FilePath $ExecutablePath -WorkingDirectory $WorkspaceRoot `
        -PassThru -NoNewWindow
    if ($Open) {
        Open-ProjectBrowser -BrowserPort $Port
    }
    return $process
}

function Stop-ProjectServer {
    param([System.Diagnostics.Process]$Process)

    if ($null -ne $Process) {
        if (-not $Process.HasExited) {
            $Process.Kill()
            $Process.WaitForExit()
        }
        $Process.Dispose()
    }
}

function Invoke-CapabilityAudit {
    Write-Host "`n[Aether SmartBuild Capability Audit]"
    Write-Host "Using Cargo and Rust capabilities already installed..."

    $cargo = Get-Command cargo -CommandType Application -ErrorAction Stop

    $metadataJson = & $cargo.Source metadata --format-version 1 --no-deps
    if ($LASTEXITCODE -ne 0) {
        throw "cargo metadata failed."
    }

    $metadata = $metadataJson | ConvertFrom-Json
    $selectedPackage = $metadata.packages | Where-Object { $_.name -eq $Package } | Select-Object -First 1
    if (-not $selectedPackage) {
        throw "Cargo package '$Package' was not found."
    }

    Write-Host ("Package: {0} v{1}" -f $selectedPackage.name, $selectedPackage.version)
    Write-Host ("Direct dependencies: {0}" -f $selectedPackage.dependencies.Count)
    Write-Host ("Cargo: {0}" -f (& $cargo.Source --version))
    Write-Host ("Rustc: {0}" -f (& rustc --version))

    Write-Host "`nFeature graph:"
    & $cargo.Source tree -e features -p $Package --depth 2
    if ($LASTEXITCODE -ne 0) {
        throw "cargo tree failed."
    }

    Write-Host "`nWarm build sample:"
    $watch = [System.Diagnostics.Stopwatch]::StartNew()
    & $cargo.Source build --profile $BuildProfile -p $Package --bin $Binary
    $buildExitCode = $LASTEXITCODE
    $watch.Stop()
    if ($buildExitCode -ne 0) {
        throw "Capability audit build failed."
    }
    Write-Host ("Elapsed: {0:N0} ms" -f $watch.ElapsedMilliseconds)
    Write-Host "No project files or manifests were modified."
}

Push-Location $WorkspaceRoot
try {
    if ($Audit) {
        Invoke-CapabilityAudit
        exit 0
    }

    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw 'cargo was not found on PATH.'
    }

    if (-not (Invoke-ProjectBuild)) {
        exit 1
    }
    if ($BuildOnly) {
        exit 0
    }

    $env:AETHER_PORT = "$Port"
    if ($LiveReload) {
        try {
            $LiveReloadServer = Start-LiveReloadServer -ListenPort $LiveReloadPort
            $LiveReloadState = $LiveReloadServer.State
        }
        catch {
            Write-Warning "Live reload disabled: $($_.Exception.Message)"
            $LiveReloadServer = $null
            $LiveReloadState = $null
        }
    }
    $snapshot = Get-SourceSnapshot $WorkspaceRoot
    $ServerProcess = Start-ProjectServer
    Publish-LiveReload $LiveReloadState

    while ($true) {
        Start-Sleep -Milliseconds $PollMilliseconds

        if ($null -ne $ServerProcess -and $ServerProcess.HasExited) {
            Write-Warning "$Binary exited with code $($ServerProcess.ExitCode); waiting for a source change."
            $ServerProcess.Dispose()
            $ServerProcess = $null
        }

        $current = Get-SourceSnapshot $WorkspaceRoot
        $changed = Get-ChangedPaths $snapshot $current
        if ($changed.Count -eq 0) {
            continue
        }

        Write-Host "`nSource changes detected:"
        foreach ($path in $changed) {
            Write-Host ("  " + $path.Substring($WorkspaceRoot.Length).TrimStart([char[]]@('\', '/')))
        }

        $snapshot = $current
        Stop-ProjectServer $ServerProcess
        $ServerProcess = $null

        if (Invoke-ProjectBuild) {
            $ServerProcess = Start-ProjectServer
            Publish-LiveReload $LiveReloadState
        }
        else {
            Write-Warning 'Build failed; the server remains stopped until the next source change.'
        }
    }
}
finally {
    Stop-ProjectServer $ServerProcess
    Stop-LiveReloadServer $LiveReloadServer
    if ($HadPortOverride) {
        $env:AETHER_PORT = $PreviousPort
    }
    else {
        Remove-Item Env:AETHER_PORT -ErrorAction SilentlyContinue
    }
    Pop-Location
}
