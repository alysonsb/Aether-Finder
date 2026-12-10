; Aether Finder Installer Script (Inno Setup 6) — Kaspersky-Clean Build
#define MyAppName "Aether Finder"
#define MyAppVersion "1.0.0"
#define MyAppPublisher "Aether"
#define MyAppExeName "aether-finder.exe"

[Setup]
AppId={{8D4F62C1-4E9B-4B6A-9E3E-7A2F5A8D1C42}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
VersionInfoVersion=1.0.0.0
VersionInfoCompany={#MyAppPublisher}
VersionInfoDescription=Aether Finder - Gerenciador de Arquivos para Windows
VersionInfoProductName={#MyAppName}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableDirPage=no
DisableProgramGroupPage=yes
; Permite escolher "Apenas para o usuário atual" ou "Todos os usuários (Administrador)"!
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=AetherFinder-Setup
SetupIconFile=..\assets\aether.ico
UninstallDisplayIcon={app}\{#MyAppExeName}
UninstallDisplayName={#MyAppName}
Compression=zip
SolidCompression=no
WizardStyle=modern
CloseApplications=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar ícone na Área de Trabalho (com atalho nativo Ctrl+Alt+E)"; GroupDescription: "Atalhos:"
Name: "replace_explorer"; Description: "Definir Aether Finder como gerenciador padrão ao abrir pastas"; GroupDescription: "Integração com o Windows:"; Flags: unchecked

[Files]
Source: "..\target\release\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\aether.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\aether.ico"; HotKey: "ctrl+alt+e"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\aether.ico"; Tasks: desktopicon

[Registry]
; HKA grava em HKCU (perfil atual) ou HKLM (todos os usuários com Administrador) e limpa automaticamente ao desinstalar!
Root: HKA; Subkey: "Software\Classes\Folder\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""; Tasks: replace_explorer; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Folder\shell\open\command"; ValueType: string; ValueName: "DelegateExecute"; ValueData: ""; Tasks: replace_explorer; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir o {#MyAppName} agora"; Flags: nowait postinstall skipifsilent
