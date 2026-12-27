param([Parameter(Mandatory)][string]$Zip, [Parameter(Mandatory)][string]$Version)
$ErrorActionPreference = 'Stop'
$testDir = Join-Path ([IO.Path]::GetTempPath()) ("ytdl portable " + [guid]::NewGuid())
Expand-Archive -LiteralPath $Zip -DestinationPath $testDir
$root = Join-Path $testDir 'YouTubeDownloader'
$exe = Join-Path $root 'YouTubeDownloader.exe'
$stage = Join-Path $root '.ytdl-update'
$handler = 'HKCU:\Software\Classes\ytdl\shell\open\command'
function Read-Handler {
    $value = Get-Item -LiteralPath $handler -ErrorAction SilentlyContinue
    if ($value) { $value.GetValue('') }
}
$before = Read-Handler
if ((& $exe --version | Out-String).Trim() -ne $Version) { throw 'Wrong app version' }
if ((Get-Content -LiteralPath "$root\extension\manifest.json" -Raw | ConvertFrom-Json).version -ne $Version) { throw 'Wrong extension version' }
if (@(Get-ChildItem -LiteralPath $root -Filter '*.exe' -Recurse).Count -ne 1) { throw 'Unexpected bundled tools' }
$sentinels = @('test-fixture','config.json','_internal\yt-dlp.exe','_internal\deno.exe','ffmpeg.exe','ffprobe.exe','keep.mp4')
foreach ($name in $sentinels) { [IO.File]::WriteAllText((Join-Path $root $name), '{}') }
$env:YTDL_TEST_PORTABLE = $root
$env:YTDL_TEST_ZIP = $Zip
try {
    foreach ($busy in $true,$false) {
        $content = Join-Path $root 'extension\content.js'
        [IO.File]::WriteAllText($content, 'previous')
        $lock = $null
        try {
            # Fail after the first replacement to exercise rollback.
            if ($busy) { $lock = [IO.File]::OpenRead("$root\extension\manifest.json") }
            cargo test --locked --release prepare_portable_test -- --ignored
            if ($LASTEXITCODE) { throw 'Update preparation failed' }
            $timer = [Diagnostics.Stopwatch]::StartNew()
            do {
                Start-Sleep -Milliseconds 250
                $running = Get-Process -Name YouTubeDownloader -ErrorAction SilentlyContinue |
                    Where-Object { $_.Path -eq $exe -and $_.MainWindowHandle -ne 0 }
                if ($timer.Elapsed.TotalSeconds -gt 50) {
                    Get-Content -LiteralPath "$stage\error.txt" -ErrorAction SilentlyContinue
                    throw "Update did not reopen the app or clean up in $root"
                }
            } while (!$running -or (Test-Path -LiteralPath $stage))
            if (!$running.CloseMainWindow() -or !$running.WaitForExit(10000)) { throw 'Could not close test window' }
        } finally { if ($lock) { $lock.Dispose() } }
        if (([IO.File]::ReadAllText($content) -eq 'previous') -ne $busy) { throw 'Wrong rollback state' }
        if ((Read-Handler) -ne $before) { throw 'Changed protocol without consent' }
        foreach ($name in $sentinels) {
            if ([IO.File]::ReadAllText((Join-Path $root $name)) -ne '{}') { throw "Lost $name" }
        }
        Write-Output "Portable update passed (locked file: $busy)"
    }
} finally {
    $env:YTDL_TEST_PORTABLE = $null
    $env:YTDL_TEST_ZIP = $null
}
# Only remove the unique, disposable test tree.
$resolved = (Resolve-Path -LiteralPath $testDir).Path
if ($resolved -eq $testDir -and (Test-Path -LiteralPath "$root\test-fixture") -and
    !(Get-ChildItem -LiteralPath $resolved -Recurse -Force -Attributes ReparsePoint)) {
    Remove-Item -LiteralPath $resolved -Recurse -Force
}
