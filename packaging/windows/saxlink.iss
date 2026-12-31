; SaxLink für Windows: der Installer (Inno Setup 6). Nach logbeamlink.iss,
; © 2026 Octávio Filipe Pereira Gonçalves, CT7BFV; angepasst von Daniel Gappel, DA6NEL. GPL v3 oder später.
; Installiert ohne Administratorrechte für den angemeldeten Benutzer nach %LOCALAPPDATA%\Programs\SaxLink.
; Einstellungen, Logbuch und Aufnahmen bleiben beim Entfernen erhalten.
#ifndef Version
  #define Version "0.0.0"
#endif
#ifndef Ordner
  #define Ordner "..\..\dist\SaxLink"
#endif
#ifndef Ziel
  #define Ziel "..\..\dist"
#endif

[Setup]
AppId={{B7C0E1D4-3A5F-4E0B-9C64-DA6E1AC0F0B2}
AppName=SAXLINK
AppVersion={#Version}
AppVerName=SAXLINK {#Version}
AppPublisher=Daniel Gappel DA6NEL
AppCopyright=© 2026 Daniel Gappel DA6NEL, Octávio Filipe Pereira Gonçalves CT7BFV, KI6UIT · GPL-3.0-or-later
; ohne den Zusatz einer Testversion (1.1.0-test1), hier sind nur Zahlen erlaubt
VersionInfoVersion={#Pos('-', Version) > 0 ? Copy(Version, 1, Pos('-', Version) - 1) : Version}.0
DefaultDirName={autopf}\SaxLink
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#Ziel}
OutputBaseFilename=SAXLINK-{#Version}-Windows-Setup
SetupIconFile=saxlink.ico
UninstallDisplayIcon={app}\bin\saxlink.exe
UninstallDisplayName=SAXLINK
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "de"; MessagesFile: "compiler:Languages\German.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"

[InstallDelete]
Type: filesandordirs; Name: "{app}\bin"
Type: filesandordirs; Name: "{app}\lib"
Type: filesandordirs; Name: "{app}\share"
; Windows behält sonst die alte Schreibweise SaxLink
Type: files; Name: "{autoprograms}\SaxLink.lnk"
Type: files; Name: "{autodesktop}\SaxLink.lnk"; Tasks: desktopicon

[Files]
Source: "{#Ordner}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\SAXLINK"; Filename: "{app}\bin\saxlink.exe"; WorkingDir: "{app}\bin"; AppUserModelID: "de.da6nel.SaxLink"
Name: "{autodesktop}\SAXLINK"; Filename: "{app}\bin\saxlink.exe"; WorkingDir: "{app}\bin"; AppUserModelID: "de.da6nel.SaxLink"; Tasks: desktopicon

[Run]
; einmal je Rechner: sind die UDP-Ports 5198 und 5199 von außen erreichbar? Die Installation scheitert nie daran.
Filename: "{app}\bin\saxlink.exe"; Parameters: "--netztest"; StatusMsg: "Die Verbindung zum EchoLink-Netz wird geprüft ..."; Flags: runhidden waituntilterminated
Filename: "{app}\bin\saxlink.exe"; Description: "{cm:LaunchProgram,SAXLINK}"; Flags: nowait postinstall skipifsilent
