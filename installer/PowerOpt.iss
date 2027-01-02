; PowerOpt Windows 11 Self-Contained Installer (Inno Setup 6)
; Supports both x64 (Intel/AMD) and ARM64 (Snapdragon/ARM) via /DMyArch=x64|arm64.
; Binary is compiled with static CRT (+crt-static): zero runtime prerequisites required.

#define MyAppName "PowerOpt"
#ifndef MyAppVersion
  #define MyAppVersion "2.2.0"
#endif
#ifndef MyArch
  #define MyArch "x64"
#endif
#ifndef MyExeSource
  #define MyExeSource "..\poweropt-rs\target\x86_64-pc-windows-msvc\release\PowerOpt.exe"
#endif

#if MyArch == "arm64"
  #define MyArchAllowed "arm64"
  #define MyArchInstall "arm64"
#else
  #define MyArchAllowed "x64compatible"
  #define MyArchInstall "x64compatible"
#endif

#define MyAppPublisher "SwissDev"
#define MyAppURL "https://power-opt.web.app"
#define MyAppRepoURL "https://github.com/swissdev-ch/power-opt"
#define MyAppExeName "PowerOpt.exe"

[Setup]
AppId={{8F3B9C12-4A7E-4D62-9B18-2E74C9A105F3}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppRepoURL}
AppUpdatesURL={#MyAppRepoURL}/releases
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile=..\LICENSE
PrivilegesRequired=admin
ArchitecturesAllowed={#MyArchAllowed}
ArchitecturesInstallIn64BitMode={#MyArchInstall}
OutputDir=..\Build\Installer
OutputBaseFilename=PowerOpt-Setup-v{#MyAppVersion}-win-{#MyArch}
SetupIconFile=..\poweropt-rs\assets\poweropt.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
CloseApplications=force
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "Start PowerOpt silently in the system tray when Windows starts"; GroupDescription: "Startup:"

[Files]
Source: "{#MyExeSource}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "PowerOpt"; ValueData: """{app}\{#MyAppExeName}"" --minimized"; Flags: uninsdeletevalue; Tasks: autostart

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
