; Per-user Inno Setup installer for fa-en-dictation (no administrator privileges required).
; Build with scripts\build-installer.ps1 after scripts\build-release.ps1.
#ifndef AppVersion
  #define AppVersion "0.2.3"
#endif
#ifndef SourceDir
  #define SourceDir "..\dist\fa-en-dictation-v" + AppVersion + "-win-x64"
#endif
#ifndef OutputDir
  #define OutputDir "..\dist"
#endif

[Setup]
AppId={{E7B6A1C2-4D3F-4A5B-9C8D-2E1F0A9B8C7D}
AppName=fa-en-dictation
AppVersion={#AppVersion}
AppVerName=fa-en-dictation {#AppVersion}
AppPublisher=maz557
AppPublisherURL=https://github.com/maz557/fa-en-dictation
AppSupportURL=https://github.com/maz557/fa-en-dictation/issues
AppUpdatesURL=https://github.com/maz557/fa-en-dictation/releases
AppComments=Offline Persian/English dictation. ASR engine and models: TinyASR (Apache-2.0). Designed, directed and tested by maz557; code implemented by AI (OpenCode).
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany=maz557
VersionInfoDescription=fa-en-dictation per-user installer
VersionInfoProductName=fa-en-dictation
DefaultDirName={localappdata}\Programs\fa-en-dictation
DefaultGroupName=fa-en-dictation
DisableProgramGroupPage=yes
AllowNoIcons=yes
PrivilegesRequired=lowest
OutputDir={#OutputDir}
OutputBaseFilename=fa-en-dictation-v{#AppVersion}-win-x64-setup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
LicenseFile={#SourceDir}\LICENSE
UninstallDisplayIcon={app}\fa-en-dictation.exe
UninstallDisplayName=fa-en-dictation {#AppVersion}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "autostart"; Description: "Start fa-en-dictation when I sign in (optional; stored in HKCU Run)"; GroupDescription: "Startup:"; Flags: unchecked
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Excludes: "settings.txt"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\fa-en-dictation"; Filename: "{app}\fa-en-dictation.exe"; WorkingDir: "{app}"
Name: "{group}\Uninstall fa-en-dictation"; Filename: "{uninstallexe}"
Name: "{autodesktop}\fa-en-dictation"; Filename: "{app}\fa-en-dictation.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "FaEnDictation"; ValueData: """{app}\fa-en-dictation.exe"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\fa-en-dictation.exe"; Description: "{cm:LaunchProgram,fa-en-dictation}"; Flags: nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'FaEnDictation');
end;
