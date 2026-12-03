; MinuxKey's Windows installer (specs/013-windows-installer, contracts/installer.md).
;
; Inno Setup script. Build it with scripts\windows\package.ps1, which builds the DLLs, stages
; them and runs:
;   ISCC /DAppVersion=<version> /DStageDir=<staged files> /DOutputDir=<folder> minuxkey.iss
;
; What it does, in order:
; 1. [Setup]: one installer for x64 and Arm64 Windows 10/11, installed for every user of the PC
;    (TSF keyboards are registered machine-wide), so it asks for administrator approval once.
; 2. [Files]: the DLLs for the PC's architecture and for 32-bit apps, each registered with
;    regsvr32 (`regserver`). On Arm64 the registered DLL is the Arm64X forwarder (research R2).
; 3. [Run]: user-setup.ps1 as the *signed-in* user (`runasoriginaluser`): adds the keyboard, and
;    (the last page's checkbox) the default-keyboard settings.
; 4. [UninstallRun] / uninstall: user-setup.ps1 -Uninstall, then DllUnregisterServer and the files.
; 5. [Code]: refuses downgrades, and renames loaded DLLs on upgrade so no app has to close.

#ifndef AppVersion
  #error Pass the version: ISCC /DAppVersion=x.y.z (package.ps1 does).
#endif
#ifndef StageDir
  #error Pass the staged files: ISCC /DStageDir=<folder> (package.ps1 does).
#endif
#ifndef OutputDir
  #define OutputDir "."
#endif
; The repository root, for files that aren't built (licenses, icon, user-setup.ps1).
#define Repo AddBackslash(SourcePath) + "..\.."

[Setup]
; Fixed forever: Windows recognizes an installed MinuxKey (upgrades, the Settings → Apps entry) by
; it. `{{` is how Inno writes a literal `{`.
AppId={{AE1B79B1-2275-43B2-B997-41F4CF0CBDF3}
AppName=MinuxKey
AppVersion={#AppVersion}
AppVerName=MinuxKey {#AppVersion}
AppPublisher=Khoa Dinh Truong
AppPublisherURL=https://github.com/mrkhoa99/minuxkey
AppSupportURL=https://github.com/mrkhoa99/minuxkey/issues
VersionInfoVersion={#AppVersion}
; Windows 10 or 11 on x64, or on Arm64 (Windows 11 on Arm also matches x64compatible; Windows 10
; on Arm only matches arm64). 32-bit Windows matches neither: Setup says it isn't supported.
ArchitecturesAllowed=x64compatible or arm64
; 64-bit mode: Program Files and System32 are the PC's own (Arm64 on an Arm64 PC).
ArchitecturesInstallIn64BitMode=x64compatible or arm64
MinVersion=10.0
PrivilegesRequired=admin
; The folder is fixed: the developer scripts use the same one (research R5).
DefaultDirName={autopf}\MinuxKey
DisableDirPage=yes
DisableProgramGroupPage=yes
; Don't offer to close apps that have MinuxKey loaded: [Code] renames those DLLs instead (R4).
CloseApplications=no
RestartApplications=no
OutputDir={#OutputDir}
OutputBaseFilename=MinuxKey-{#AppVersion}-setup
SetupIconFile={#Repo}\crates\minuxkey-windows\res\leaf.ico
; Settings → Apps shows the bamboo leaf: icon 0 of the 32-bit DLL, present on every PC.
UninstallDisplayIcon={app}\x86\minuxkey.dll,0
UninstallDisplayName=MinuxKey
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
; The last page's checkbox (research R8): it names both side effects.
english.MakeDefault=Use MinuxKey as my default keyboard (each window keeps its own keyboard; Windows' Ctrl+Shift keyboard switch is turned off)
english.AddingKeyboard=Adding the MinuxKey keyboard...
english.NewerInstalled=MinuxKey %1 is already installed, which is newer than this installer (%2). Uninstall it first to go back to an older version.

[Files]
; x64 PCs: the x86_64 build, registered with the 64-bit regsvr32.
Source: "{#StageDir}\x64\minuxkey.dll"; DestDir: "{app}\x64"; Flags: ignoreversion regserver uninsrestartdelete 64bit; Check: not IsArm64
; Arm64 PCs: the two real DLLs, then the forwarder that is registered (Inno registers after copying
; every file, so both targets are in place by then).
Source: "{#StageDir}\arm64\minuxkey_arm64.dll"; DestDir: "{app}\arm64"; Flags: ignoreversion uninsrestartdelete; Check: IsArm64
Source: "{#StageDir}\arm64\minuxkey_x64.dll"; DestDir: "{app}\arm64"; Flags: ignoreversion uninsrestartdelete; Check: IsArm64
Source: "{#StageDir}\arm64\minuxkey.dll"; DestDir: "{app}\arm64"; Flags: ignoreversion regserver uninsrestartdelete 64bit; Check: IsArm64
; Every PC: the 32-bit build for 32-bit apps, registered with the 32-bit regsvr32.
Source: "{#StageDir}\x86\minuxkey.dll"; DestDir: "{app}\x86"; Flags: ignoreversion regserver uninsrestartdelete 32bit
; The per-user steps (contracts/user-setup.md) and the licenses.
Source: "{#Repo}\scripts\windows\user-setup.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Repo}\LICENSE-MIT"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Repo}\LICENSE-APACHE"; DestDir: "{app}"; Flags: ignoreversion

[Run]
; As the signed-in user, not the administrator who approved the prompt: these change HKCU.
; Windows PowerShell 5.1 is part of Windows 10 and 11; -ExecutionPolicy Bypass applies to this one
; process only.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\user-setup.ps1"" -Install"; StatusMsg: "{cm:AddingKeyboard}"; Flags: runasoriginaluser runhidden waituntilterminated
; The checkbox on the last page, ticked by default. Silent installs run it too, unless the command
; line has /NODEFAULTKEYBOARD.
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\user-setup.ps1"" -Install -MakeDefault"; Description: "{cm:MakeDefault}"; Flags: postinstall runasoriginaluser runhidden waituntilterminated; Check: not HasNoDefaultKeyboardSwitch

[UninstallRun]
; First step of uninstalling, before the DLLs are unregistered. Inno can't run this as another
; user, so it changes the settings of the account that runs the uninstall (research R3).
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\user-setup.ps1"" -Uninstall"; Flags: runhidden waituntilterminated; RunOnceId: "UserSetupUninstall"

[UninstallDelete]
; Old DLLs an upgrade renamed (see [Code]); any still in use go at the next restart.
Type: files; Name: "{app}\x64\*.old"
Type: files; Name: "{app}\arm64\*.old"
Type: files; Name: "{app}\x86\*.old"

[Code]
const
  MOVEFILE_DELAY_UNTIL_REBOOT = 4;
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{AE1B79B1-2275-43B2-B997-41F4CF0CBDF3}_is1';

// Windows' MoveFileEx. With no new name and MOVEFILE_DELAY_UNTIL_REBOOT it deletes the file at
// the next restart. (Inno's own RestartReplace would also ask the user to restart.) The second
// parameter is a pointer; 0 passes NULL.
function MoveFileExW(ExistingName: String; NewName: Cardinal; Flags: Cardinal): Boolean;
  external 'MoveFileExW@kernel32.dll stdcall';

// /NODEFAULTKEYBOARD on the command line: leave the checkbox's settings alone in silent installs.
function HasNoDefaultKeyboardSwitch: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/NODEFAULTKEYBOARD') = 0 then
      Result := True;
end;

// Refuse to install an older version over a newer one (spec edge case). Returning False ends
// Setup without changing anything.
function InitializeSetup: Boolean;
var
  Installed: String;
  InstalledVersion, ThisVersion: Int64;
begin
  Result := True;
  if RegQueryStringValue(HKLM, UninstallKey, 'DisplayVersion', Installed) then
    if StrToVersion(Installed, InstalledVersion) and StrToVersion('{#AppVersion}', ThisVersion) then
      if ComparePackedVersion(InstalledVersion, ThisVersion) > 0 then
      begin
        SuppressibleMsgBox(FmtMessage(CustomMessage('NewerInstalled'), [Installed, '{#AppVersion}']),
          mbError, MB_OK, IDOK);
        Result := False;
      end;
end;

// Apps that have MinuxKey loaded keep the DLL file open, so it can't be overwritten, but it can be
// renamed. Rename each one to <name>.<n>.old, have Windows delete it at the next restart, and the
// new files then copy without a "close these apps" prompt (research R4). Old *.old files from
// earlier upgrades or a developer install are deleted now if nothing uses them any more.
// The names of the files in Folder that match Pattern (collected first, so renaming them later
// doesn't disturb the search).
function FilesMatching(Folder, Pattern: String): TArrayOfString;
var
  Found: TFindRec;
  Count: Integer;
begin
  Count := 0;
  SetArrayLength(Result, 0);
  if FindFirst(Folder + '\' + Pattern, Found) then
  try
    repeat
      SetArrayLength(Result, Count + 1);
      Result[Count] := Found.Name;
      Count := Count + 1;
    until not FindNext(Found);
  finally
    FindClose(Found);
  end;
end;

procedure SetAsideLoadedDlls(Folder: String);
var
  Names: TArrayOfString;
  Old: String;
  I, N: Integer;
begin
  Names := FilesMatching(Folder, '*.old');
  for I := 0 to GetArrayLength(Names) - 1 do
    DeleteFile(Folder + '\' + Names[I]);
  Names := FilesMatching(Folder, 'minuxkey*.dll');
  for I := 0 to GetArrayLength(Names) - 1 do
  begin
    N := 0;
    repeat
      N := N + 1;
      Old := Folder + '\' + Names[I] + '.' + IntToStr(N) + '.old';
    until not FileExists(Old);
    if RenameFile(Folder + '\' + Names[I], Old) then
      MoveFileExW(Old, 0, MOVEFILE_DELAY_UNTIL_REBOOT);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
  begin
    SetAsideLoadedDlls(ExpandConstant('{app}\x64'));
    SetAsideLoadedDlls(ExpandConstant('{app}\arm64'));
    SetAsideLoadedDlls(ExpandConstant('{app}\x86'));
  end;
end;
