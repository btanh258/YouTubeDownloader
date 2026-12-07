@echo off
setlocal
for %%I in ("%~dp0YouTubeDownloader.exe" "%LOCALAPPDATA%\YouTubeDownloader\YouTubeDownloader.exe" "%~dp0target\release\YouTubeDownloader.exe") do (
    if exist "%%~I" (
        start "" /wait "%%~I" --register
        exit /b
    )
)
echo Khong tim thay YouTubeDownloader.exe. Hay chay bo Setup hoac build.ps1.
exit /b 1
