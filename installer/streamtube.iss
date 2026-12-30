; MethodTube installer (Inno Setup 6)
; Build:  ISCC.exe /DAppVersion=1.2.5 installer\streamtube.iss
; Needs a release build in target\release and libmpv-2.dll in third_party\mpv.

#ifndef AppVersion
  #define AppVersion "1.2.5"
#endif
#define AppName "MethodTube"
#define AppExe "streamtube.exe"
#define Root ".."

[Setup]
AppId={{6F1D7C1E-5B7A-4C1D-9A55-2E7A0C3B9F41}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=fateraptor13-dotcom
AppPublisherURL=https://github.com/fateraptor13-dotcom/Stream-Tube-Desktop
AppSupportURL=https://github.com/fateraptor13-dotcom/Stream-Tube-Desktop/issues
AppUpdatesURL=https://github.com/fateraptor13-dotcom/Stream-Tube-Desktop/releases
; per-user install: no admin prompt, and the in-app updater can replace files
PrivilegesRequired=lowest
DefaultDirName={localappdata}\Programs\{#AppName}
DefaultGroupName={#AppName}
; it was called Stream Tube, then Method Tube, before; an update moves to the new name
UsePreviousGroup=no
DisableProgramGroupPage=yes
DisableDirPage=auto
OutputDir={#Root}\dist
OutputBaseFilename=MethodTube-{#AppVersion}-setup
SetupIconFile={#Root}\assets\streamtube.ico
UninstallDisplayIcon={app}\{#AppExe}
UninstallDisplayName={#AppName}
Uninstallable=not IsPortableUpdate
CreateUninstallRegKey=not IsPortableUpdate
LicenseFile={#Root}\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "{#Root}\target\release\{#AppExe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\third_party\mpv\libmpv-2.dll"; DestDir: "{app}"; Flags: ignoreversion
; Khronos Vulkan loader, used only when Windows has no vulkan-1.dll (see src/player/mpv.rs)
Source: "{#Root}\third_party\vulkan\vulkan-1.dll"; DestDir: "{app}\vulkan"; Flags: ignoreversion
Source: "{#Root}\third_party\vulkan\LICENSE.txt"; DestDir: "{app}\vulkan"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "{#Root}\README.md"; DestDir: "{app}"; Flags: ignoreversion; Check: IsPortableUpdate

[Icons]
; an update leaves working shortcuts alone: rewriting them put back the default icon in
; place of the accent colour's (see src/ui/app_icon.rs)
Name: "{group}\{#AppName}"; Filename: "{app}\{#AppExe}"; Check: NeedsShortcut('{group}\{#AppName}.lnk')
Name: "{group}\Uninstall {#AppName}"; Filename: "{uninstallexe}"; Check: not IsPortableUpdate
Name: "{userdesktop}\{#AppName}"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon; Check: NeedsShortcut('{userdesktop}\{#AppName}.lnk')

[InstallDelete]
; shortcuts under the old names
Type: files; Name: "{userprograms}\Stream Tube\Stream Tube.lnk"; Check: not IsPortableUpdate
Type: files; Name: "{userprograms}\Stream Tube\Uninstall Stream Tube.lnk"; Check: not IsPortableUpdate
Type: dirifempty; Name: "{userprograms}\Stream Tube"; Check: not IsPortableUpdate
Type: files; Name: "{userdesktop}\Stream Tube.lnk"; Check: not IsPortableUpdate
Type: files; Name: "{userprograms}\Method Tube\Method Tube.lnk"; Check: not IsPortableUpdate
Type: files; Name: "{userprograms}\Method Tube\Uninstall Method Tube.lnk"; Check: not IsPortableUpdate
Type: dirifempty; Name: "{userprograms}\Method Tube"; Check: not IsPortableUpdate
Type: files; Name: "{userdesktop}\Method Tube.lnk"; Check: not IsPortableUpdate

[Registry]
; streamtube:// links (used by the browser userscript) open the app
Root: HKCU; Subkey: "Software\Classes\streamtube"; ValueType: string; ValueName: ""; ValueData: "URL:MethodTube"; Flags: uninsdeletekey; Check: not IsPortableUpdate
Root: HKCU; Subkey: "Software\Classes\streamtube"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""; Check: not IsPortableUpdate
Root: HKCU; Subkey: "Software\Classes\streamtube\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#AppExe},0"; Check: not IsPortableUpdate
Root: HKCU; Subkey: "Software\Classes\streamtube\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#AppExe}"" ""%1"""; Check: not IsPortableUpdate

[Run]
; also runs after a silent in-app update, so the app comes back by itself
Filename: "{app}\{#AppExe}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall runascurrentuser

[UninstallDelete]
Type: filesandordirs; Name: "{app}"

[Code]
function IsPortableUpdate: Boolean;
begin
  Result := ExpandConstant('{param:PORTABLEUPDATE|0}') = '1';
end;

function NeedsShortcut(Link: String): Boolean;
var
  Shell, Shortcut: Variant;
begin
  Result := not IsPortableUpdate;
  Link := ExpandConstant(Link);
  if not Result or not FileExists(Link) then
    Exit;
  try
    Shell := CreateOleObject('WScript.Shell');
    Shortcut := Shell.CreateShortcut(Link);
    Result := CompareText(Shortcut.TargetPath, ExpandConstant('{app}\{#AppExe}')) <> 0;
  except
    Result := True;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  AppDir: String;
begin
  Result := '';
  if not IsPortableUpdate then
    Exit;

  AppDir := AddBackslash(ExpandConstant('{app}'));
  if (ExpandConstant('{param:DIR|}') = '') or
     not FileExists(AppDir + '{#AppExe}') or
     not FileExists(AppDir + 'libmpv-2.dll') or
     (not FileExists(AppDir + 'streamtube.portable') and not FileExists(AppDir + 'README.md')) then
    Result := 'Select the folder containing your extracted MethodTube portable copy.';
end;
