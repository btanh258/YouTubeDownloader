param(
    [Parameter(Mandatory)][string]$AppDir,
    [Parameter(Mandatory)][int]$ParentId
)
$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Resolve-Path -LiteralPath $AppDir).ProviderPath).TrimEnd('\')
$manifest = Join-Path $root 'package-files.json'
$exe = Join-Path $root 'YouTubeDownloader.exe'
if (!(Test-Path -LiteralPath $exe -PathType Leaf)) { throw 'Application executable missing' }
$packageFiles = Get-Content -LiteralPath $manifest -Raw -Encoding UTF8 | ConvertFrom-Json
$files = @('YouTubeDownloader.exe', 'package-files.json', 'ffmpeg.exe', 'ffprobe.exe',
    '_internal\yt-dlp.exe', '_internal\deno.exe',
    'config.json', 'YouTubeDownloader.log', 'YouTubeDownloader.portable',
    'extension\manifest.json', 'extension\content.js',
    'extension\icon-16.png', 'extension\icon-32.png', 'extension\icon-48.png', 'extension\icon-128.png')

# Validate the complete package list before changing any files.
foreach ($entry in $packageFiles) {
    if ($entry -notmatch '^_internal[/\\]' -or $entry -match '(^|[/\\])\.\.?([/\\]|$)|:') {
        throw 'Invalid package manifest'
    }
}
$directories = [Collections.Generic.HashSet[string]]::new([StringComparer]::OrdinalIgnoreCase)
$targets = foreach ($entry in ($files + $packageFiles)) {
    $target = [IO.Path]::GetFullPath((Join-Path $root $entry))
    if (!$target.StartsWith("$root\", [StringComparison]::OrdinalIgnoreCase)) { throw 'Invalid path' }
    for ($dir = [IO.Path]::GetDirectoryName($target); $dir -ne $root; $dir = [IO.Path]::GetDirectoryName($dir)) {
        if (!$directories.Add($dir)) { break }
        if ((Test-Path -LiteralPath $dir) -and ((Get-Item -Force -LiteralPath $dir).Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Refusing to traverse a directory link'
        }
    }
    $target
}
if (Get-Process -Id $ParentId -ErrorAction SilentlyContinue) {
    Wait-Process -Id $ParentId -Timeout 60 -ErrorAction SilentlyContinue
    if (Get-Process -Id $ParentId -ErrorAction SilentlyContinue) { throw 'Application still running' }
}

$scheme = 'HKCU:\Software\Classes\ytdl'
$handler = Get-Item -LiteralPath "$scheme\shell\open\command" -ErrorAction SilentlyContinue
if ($handler -and $handler.GetValue('') -eq ('"{0}" "%1"' -f $exe)) {
    Remove-Item -LiteralPath $scheme -Recurse
}
$shortcut = Join-Path ([Environment]::GetFolderPath('DesktopDirectory')) 'YouTube Downloader.lnk'
if (Test-Path -LiteralPath $shortcut -PathType Leaf) {
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    if ($link.TargetPath -eq $exe) { [IO.File]::Delete($shortcut) }
}
foreach ($target in $targets) {
    if ([IO.File]::Exists($target)) { [IO.File]::Delete($target) }
}
$null = $directories.Add($root)
foreach ($dir in ($directories | Sort-Object Length -Descending)) {
    if ([IO.Directory]::Exists($dir) -and ![IO.Directory]::GetFileSystemEntries($dir).Length) {
        [IO.Directory]::Delete($dir)
    }
}
