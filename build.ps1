param([switch]$Test)
$ErrorActionPreference = 'Stop'
Push-Location $PSScriptRoot
try {
    if ($Test) {
        cargo test --locked --release
        if ($LASTEXITCODE) { throw 'Rust tests failed' }
        node tests/extension-navigation.cjs
        if ($LASTEXITCODE) { throw 'Extension tests failed' }
    }
    cargo build --locked --release
    if ($LASTEXITCODE) { throw 'Cargo build failed' }
    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $cargoDir = $metadata.target_directory
    $exe = Join-Path $cargoDir 'release/YouTubeDownloader.exe'
    $version = (& $exe --version | Out-String).Trim()
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid application version' }
    # Assemble in a new empty directory. The legacy dist folder can contain user data.
    $stage = Join-Path $cargoDir ('stage-' + [guid]::NewGuid())
    $app = Join-Path $stage 'YouTubeDownloader'
    $internal = Join-Path $app '_internal'
    New-Item -ItemType Directory -Path $internal -Force | Out-Null
    Copy-Item -LiteralPath $exe -Destination $app
    Copy-Item -LiteralPath 'app/uninstall_portable.ps1' -Destination $internal
    Copy-Item -LiteralPath 'extension' -Destination $app -Recurse
    $list = @(Get-ChildItem -File $internal | ForEach-Object { "_internal/$($_.Name)" })
    [IO.File]::WriteAllText((Join-Path $app 'package-files.json'), (ConvertTo-Json -InputObject $list))
    $output = [IO.Directory]::CreateDirectory((Join-Path $PSScriptRoot 'Output')).FullName
    $zip = Join-Path $output "YouTubeDownloader-v$version.zip"
    Compress-Archive -LiteralPath $app -DestinationPath $zip -Force
    Write-Output $zip
    if ($Test) {
        & "$PSScriptRoot/tests/portable.ps1" -Zip $zip -Version $version
    }
} finally { Pop-Location }
