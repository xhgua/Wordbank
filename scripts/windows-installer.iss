; Wordbank Windows x64 Inno Setup Installer Script
; Build via: ISCC.exe /DMyAppVersion=0.3.0 scripts\windows-installer.iss

#ifndef MyAppVersion
  #define MyAppVersion "0.3.0"
#endif

[Setup]
AppId={{8D6B4F3E-4C2E-4F1D-9B7A-3C2E8F1A9B6D}
AppName=Wordbank
AppVersion={#MyAppVersion}
AppPublisher=Wordbank
DefaultDirName={autopf}\Wordbank
DefaultGroupName=Wordbank
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=Wordbank-Setup-x64
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\wordbank.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\wordbank.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\fonts\*"; DestDir: "{app}\assets\fonts"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\Wordbank"; Filename: "{app}\wordbank.exe"
Name: "{autodesktop}\Wordbank"; Filename: "{app}\wordbank.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\wordbank.exe"; Description: "{cm:LaunchProgram,Wordbank}"; Flags: nowait postinstall skipifsilent
