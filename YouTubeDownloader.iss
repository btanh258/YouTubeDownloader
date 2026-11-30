; Bo cai dat YouTube Downloader (ban onedir) bang Inno Setup 6.
; Giai quyet loi "thieu DLL" khi chay exe trong file zip: nguoi dung hay
; bam doi file exe ngay trong cua so zip, hoac chi keo moi file exe ra ngoai,
; nen thu muc _internal (chua python311.dll) khong nam canh exe nua.
; Bo cai dat nay giai nen CA thu muc app vao %LOCALAPPDATA%\YouTubeDownloader
; (dung cho app tu cap nhat sau nay), tao shortcut Desktop, tao muc go cai
; dat trong Control Panel. Khong can quyen admin.
;
; Build tren Windows:
;   ISCC.exe /DMyAppVersion=2.3.3 YouTubeDownloader.iss
; (Tren GitHub Actions, workflow tu truyen tag vao /DMyAppVersion.)
; Ket qua: Output\YouTubeDownloader-Setup-2.3.3.exe

#ifndef MyAppVersion
#define MyAppVersion "2.4.1"
#endif

[Setup]
AppId=YouTubeDownloader-btanh258
AppName=YouTube Downloader
AppVersion={#MyAppVersion}
AppPublisher=btanh258
DefaultDirName={localappdata}\YouTubeDownloader
DefaultGroupName=YouTube Downloader
DisableProgramGroupPage=yes
OutputDir=Output
OutputBaseFilename=YouTubeDownloader-Setup-{#MyAppVersion}
Compression=lzma2
SolidCompression=yes
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=lowest
UninstallDisplayIcon={app}\YouTubeDownloader.exe
WizardStyle=modern
Uninstallable=not IsPortable
CreateUninstallRegKey=not IsPortable
; Discard the recursive cleanup recorded in the 2.4.0 uninstall log.
UninstallLogMode=overwrite

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: checkedonce

[Files]
Source: "dist\YouTubeDownloader\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs; BeforeInstall: BackUpExistingFile
Source: "README.md"; DestDir: "{app}"; Flags: ignoreversion; Check: not IsPortable; BeforeInstall: BackUpExistingFile

[Icons]
Name: "{autodesktop}\YouTube Downloader"; Filename: "{app}\YouTubeDownloader.exe"; Tasks: desktopicon; Check: not IsPortable

[Run]
Filename: "{app}\YouTubeDownloader.exe"; Description: "{cm:LaunchProgram,YouTube Downloader}"; Flags: nowait postinstall skipifsilent
Filename: "{app}\YouTubeDownloader.exe"; Flags: nowait skipifnotsilent; Check: IsAppUpdate

[UninstallDelete]
Type: files; Name: "{app}\ffmpeg.exe"
Type: files; Name: "{app}\ffprobe.exe"
Type: files; Name: "{app}\config.json"
Type: files; Name: "{app}\YouTubeDownloader.log"
Type: files; Name: "{app}\YouTubeDownloader.portable"
Type: files; Name: "{app}\extension\manifest.json"
Type: files; Name: "{app}\extension\content.js"
Type: dirifempty; Name: "{app}\extension"
Type: dirifempty; Name: "{app}"

[Code]
var
  ReplacedFiles: TStringList;
  InstallFinished: Boolean;

function BackupPath(Index: Integer): String;
begin
  Result := ExpandConstant('{tmp}\previous-') + IntToStr(Index);
end;

procedure BackUpExistingFile;
var
  Dest: String;
begin
  Dest := CurrentFileName;
  if FileExists(Dest) then begin
    if not FileCopy(Dest, BackupPath(ReplacedFiles.Count), False) then
      RaiseException('Cannot back up ' + Dest);
    ReplacedFiles.Add(Dest);
  end;
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssInstall then
    ReplacedFiles := TStringList.Create;
  if Step = ssPostInstall then
    InstallFinished := True;
end;

procedure DeinitializeSetup;
var
  I: Integer;
begin
  if ReplacedFiles <> nil then begin
    if not InstallFinished then
      for I := ReplacedFiles.Count - 1 downto 0 do begin
        ForceDirectories(ExtractFileDir(ReplacedFiles[I]));
        if not FileCopy(BackupPath(I), ReplacedFiles[I], False) then
          Log('Could not restore ' + ReplacedFiles[I]);
      end;
    ReplacedFiles.Free;
  end;
end;

function IsPortable: Boolean;
begin
  Result := ExpandConstant('{param:PORTABLE|0}') = '1';
end;

function IsAppUpdate: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Handler: String;
begin
  if (CurUninstallStep = usPostUninstall) and
     RegQueryStringValue(HKCU, 'Software\Classes\ytdl\shell\open\command', '', Handler) and
     (CompareText(Handler, ExpandConstant('"{app}\YouTubeDownloader.exe" "%1"')) = 0) then
    RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\ytdl');
end;
