@echo off
setlocal
set "APPDIR=%LOCALAPPDATA%\YouTubeDownloader"
if not exist "%APPDIR%\YouTubeDownloader.exe" (
    echo Khong tim thay ban cai dat.
    pause
    exit /b 1
)
if not exist "%APPDIR%\package-files.json" (
    echo Hay nang cap bang bo Setup 2.4.1 tro len truoc khi go de giu cac tep rieng.
    pause
    exit /b 1
)
start "" "%APPDIR%\YouTubeDownloader.exe" --uninstall
