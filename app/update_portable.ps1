param([int]$ParentId, [string]$CurrentVersion, [string]$TargetVersion)
$ErrorActionPreference = 'Stop'
$stage = $PSScriptRoot
$root = Split-Path -Parent $stage
$exe = Join-Path $root 'YouTubeDownloader.exe'
$new = Join-Path $stage 'new'
$old = Join-Path $stage 'old'
$commit = Join-Path $stage 'commit'
$failure = Join-Path $stage 'error.txt'
$replaced = [Collections.Generic.Stack[string]]::new()
$child = $null
$handoff = $false
$recoverable = $true
$exitCode = 0
function Check-Version($path, $expected) {
    if ([Diagnostics.FileVersionInfo]::GetVersionInfo($path).ProductVersion.Trim() -ne $expected) {
        throw "Unexpected version of $path"
    }
}
try {
    if ((Split-Path -Leaf $stage) -ne '.ytdl-update') { throw 'Unexpected staging location' }
    Check-Version $exe $CurrentVersion
    Check-Version (Join-Path $new 'YouTubeDownloader.exe') $TargetVersion
    $files = Get-Content -LiteralPath (Join-Path $stage 'files.txt')
    foreach ($name in $files) {
        if ($name -notmatch '^(YouTubeDownloader\.exe|package-files\.json|_internal/uninstall_portable\.ps1|extension/(content\.js|manifest\.json|icon-(16|32|48|128)\.png))$') {
            throw 'Invalid update manifest'
        }
    }
    [IO.File]::WriteAllText((Join-Path $stage 'ready'), '')
    if (Get-Process -Id $ParentId -ErrorAction SilentlyContinue) {
        Wait-Process -Id $ParentId -Timeout 60 -ErrorAction SilentlyContinue
    }
    if (!(Test-Path -LiteralPath $commit)) { throw 'Update was not confirmed' }
    $handoff = $true
    if (Get-Process -Id $ParentId -ErrorAction SilentlyContinue) { throw 'App is still running' }
    Check-Version $exe $CurrentVersion
    foreach ($name in $files) {
        $dest = Join-Path $root $name
        $backup = Join-Path $old $name
        $source = Join-Path $new $name
        $null = [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($backup))
        $null = [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($dest))
        if ([IO.File]::Exists($dest)) { [IO.File]::Move($dest, $backup) }
        $replaced.Push($name)
        [IO.File]::Move($source, $dest)
    }
    # A successful spawn alone does not confirm that the new UI works.
    $start = [Diagnostics.ProcessStartInfo]::new($exe, '--after-update')
    $start.WorkingDirectory = $root
    $start.UseShellExecute = $false
    $start.RedirectStandardOutput = $true
    $child = [Diagnostics.Process]::Start($start)
    $line = $child.StandardOutput.ReadLineAsync()
    if (!$line.Wait(30000) -or $line.Result -ne "READY $TargetVersion") {
        throw 'The new window did not start.'
    }
} catch {
    $message = $_.Exception.Message
    $exitCode = 1
    if ($handoff) {
        try {
            if ($child -and !$child.HasExited) { $child.Kill(); $child.WaitForExit() }
            while ($replaced.Count) {
                $name = $replaced.Pop()
                $dest = Join-Path $root $name
                $backup = Join-Path $old $name
                if ([IO.File]::Exists($dest)) { [IO.File]::Move($dest, (Join-Path $new $name)) }
                if ([IO.File]::Exists($backup)) { [IO.File]::Move($backup, $dest) }
            }
        } catch {
            $recoverable = $false
            $message += " Restore failed. Backup: $old. " + $_.Exception.Message
        }
        if ($recoverable -and !(Get-Process -Id $ParentId -ErrorAction SilentlyContinue)) {
            $null = [Diagnostics.Process]::Start($exe, '--update-failed')
        }
    }
    [IO.File]::WriteAllText($failure, $message)
} finally {
    # Never delete the backup when recovery was incomplete. Only clean known files.
    if ($handoff -and $recoverable) {
        foreach ($dir in $new, $old) {
            foreach ($name in $files) {
                $file = Join-Path $dir $name
                if ([IO.File]::Exists($file)) { [IO.File]::Delete($file) }
            }
            foreach ($folder in (Join-Path $dir 'extension'), (Join-Path $dir '_internal'), $dir) {
                if ([IO.Directory]::Exists($folder)) { [IO.Directory]::Delete($folder) }
            }
        }
        foreach ($file in 'files.txt', 'ready', 'commit', 'error.txt', 'apply.ps1') {
            [IO.File]::Delete((Join-Path $stage $file))
        }
        [IO.Directory]::Delete($stage)
    }
}
exit $exitCode
