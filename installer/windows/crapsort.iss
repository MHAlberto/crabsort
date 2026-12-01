; Instalador oficial de CrapSort para Windows x64 (Inno Setup 6)
; Compilar con: iscc /DAppVersion=0.4.1 /DOutputName=crapsort-v0.4.1-windows-x64-setup installer\windows\crapsort.iss

#ifndef AppVersion
  #define AppVersion "0.4.1"
#endif

#ifndef OutputName
  #define OutputName "crapsort-v" + AppVersion + "-windows-x64-setup"
#endif

[Setup]
AppId={{8E2C6F91-4B3A-4F82-A1C9-7D3B5E9014C2}
AppName=CrapSort
AppVersion={#AppVersion}
AppVerName=CrapSort {#AppVersion}
AppPublisher=MHAlberto
AppPublisherURL=https://mhalberto.github.io/crabsort/
AppSupportURL=https://github.com/MHAlberto/crabsort/issues
AppUpdatesURL=https://github.com/MHAlberto/crabsort/releases
DefaultDirName={autopf}\CrapSort
DefaultGroupName=CrapSort
AllowNoIcons=yes
LicenseFile=..\..\LICENSE
OutputDir=..\..\dist
OutputBaseFilename={#OutputName}
SetupIconFile=..\..\assets\crapsort.ico
UninstallDisplayIcon={app}\crapsort.exe
UninstallDisplayName=CrapSort {#AppVersion}
WizardStyle=modern
WizardImageFile=wizard-large.bmp
WizardSmallImageFile=wizard-small.bmp
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
Compression=lzma2/max
SolidCompression=yes
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany=MHAlberto
VersionInfoDescription=Instalador de CrapSort - Organizador nativo de archivos en Rust
VersionInfoProductName=CrapSort

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[Files]
Source: "..\..\target\release\crapsort.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\assets\crapsort.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\CrapSort"; Filename: "{app}\crapsort.exe"; IconFilename: "{app}\crapsort.ico"; Comment: "Organizador nativo de archivos en Rust"
Name: "{group}\Desinstalar CrapSort"; Filename: "{uninstallexe}"
Name: "{autodesktop}\CrapSort"; Filename: "{app}\crapsort.exe"; IconFilename: "{app}\crapsort.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\crapsort.exe"; Description: "{cm:LaunchProgram,CrapSort}"; Flags: nowait postinstall skipifsilent
