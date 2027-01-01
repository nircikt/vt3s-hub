; VT3S HUB — Inno Setup 6 Unicode 安装脚本（Windows x64）
; 编译：ISCC.exe installer\vt3s-hub.iss
; 产物：..\dist\VT3S-HUB-{#MyAppVersion}-Setup.exe

#define MyAppName "VT3S HUB"
#define MyAppVersion "1.0.30"
#define MyAppPublisher "nircikt"
#define MyAppExeName "vt3s-hub.exe"

[Setup]
AppId={{28867157-2C6F-4C44-8B26-974775FBAFDA}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} {#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={code:GetDefaultDir}
DisableDirPage=no
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=VT3S-HUB-{#MyAppVersion}-Setup
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "chinesesimplified"; MessagesFile: "ChineseSimplified.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "开机自启（当前用户）"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\vt3s-hub.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"
Name: "{autoprograms}\{#MyAppName}\卸载 {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "VT3S HUB"; ValueData: """{app}\{#MyAppExeName}"""; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent

[Code]
function GetDefaultDir(Param: String): String;
begin
  if DirExists('D:\') then
    Result := 'D:\VT3S HUB'
  else
    Result := ExpandConstant('{localappdata}\Programs\VT3S HUB');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  LayerKey: String;
  AppPath: String;
begin
  LayerKey := 'Software\Microsoft\Windows NT\CurrentVersion\AppCompatFlags\Layers';
  if CurStep = ssPostInstall then
  begin
    AppPath := ExpandConstant('{app}\{#MyAppExeName}');
    if RegValueExists(HKEY_CURRENT_USER, LayerKey, AppPath) then
      RegDeleteValue(HKEY_CURRENT_USER, LayerKey, AppPath);
  end;
end;



