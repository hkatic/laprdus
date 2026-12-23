; -*- coding: utf-8 -*-
; LaprdusTTS SAPI5 Unified Installer
; Installs both 32-bit and 64-bit DLLs in a single directory
; Voice data is shared between architectures to avoid duplication
; Registers one SAPI5 voice for every Laprdus voice in every language it
; speaks ("Laprdus Krešimir - Croatian", "Laprdus Boštjan - Slovenian",
; "Laprdus Janusz - Polish", "Laprdus Michael - English (United Kingdom)": 89
; voices): the drivers write them when Setup
; registers them (regserver below; src/platform/windows/sapi5/src/tokens.rs),
; each the registry view of its own architecture, and remove them when they
; are unregistered. Tokens of earlier versions (one per language, one per
; voice before that) are removed on install, upgrade and repair.
; Works with NVDA, Balabolka, and all SAPI5-compatible applications

#define AppName "Laprdus"
; A nightly build names its own versions (.github/workflows/nightly.yml):
; ISCC /DAppVersion=2.0.0-nightly.20261124 /DAddonVersion=2026.11.24. The
; NVDA add-on's is the date (the NVDA add-on store takes plain numbers only),
; the version it is built with (scons version=...), since the installer
; carries that file by its name. Without them both are the release's.
#ifndef AppVersion
  #define AppVersion "2.1.0"
#endif
#ifndef AddonVersion
  #define AddonVersion AppVersion
#endif
#define AppPublisher "Hrvoje Katić"
#define AppURL "https://hrvojekatic.com/laprdus"

; Single CLSID for both architectures - Windows handles routing via registry virtualization
#define CLSID "D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F"

[Setup]
AppId={{{#CLSID}}
AppName={#AppName} SAPI5 Voices
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}
; Use single install directory for all architectures
DefaultDirName={commonpf}\{#AppName}
DefaultGroupName=Laprdus
OutputBaseFilename=Laprdus_SAPI5_Setup_{#AppVersion}
Compression=lzma2/ultra64
SolidCompression=yes
; Dark while Windows is set to dark, which Inno Setup knows since 6.6
#if Ver >= EncodeVer(6, 6, 0)
WizardStyle=modern dynamic
#else
WizardStyle=modern
#endif
; Always show directory page, but pre-fill with previous location if upgrading
DisableDirPage=no
UsePreviousAppDir=yes
; Windows 7 with Service Pack 1 is the oldest system (also the oldest an
; installer made by Inno Setup 6.3 or later runs on). Windows 7, 8 and 8.1
; get the programs built for them (dist\windows-legacy-*), Windows 10 and
; later the ordinary ones: see IsLegacyWindows in [Code].
MinVersion=6.1sp1
; Allow running on both 32-bit and 64-bit Windows
ArchitecturesAllowed=x86compatible x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
; Close applications that are using Laprdus files
CloseApplications=force
CloseApplicationsFilter=*.dll,*.exe
RestartApplications=yes
; No language dialog: Setup speaks the display language of Windows
; (/LANG=croatian and the like still force one).
ShowLanguageDialog=no
LanguageDetectionMethod=uilanguage

; Setup takes the language of Windows's display language. English comes
; first because any other display language gets the first entry. A display
; language whose LanguageID one of the files has gets that file (Croatian,
; Bosnian in Latin, Serbian in Latin); one without an exact match gets the
; first entry of its primary language (hr, sr and bs share 0x1A), so Croatian
; comes first of the three: Bosnian and Serbian in Cyrillic get Croatian.
[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "croatian"; MessagesFile: "Croatian.isl"
Name: "bosnian"; MessagesFile: "Bosnian.isl"
Name: "serbian"; MessagesFile: "Serbian.isl"
Name: "slovenian"; MessagesFile: "compiler:Languages\Slovenian.isl"
Name: "polish"; MessagesFile: "compiler:Languages\Polish.isl"

[CustomMessages]
; English defaults
english.LaprdusDesktopShortcut=Create desktop shortcut
english.LaprdusAdditionalOptions=Additional options:
english.LaprdusConfiguratorName=Laprdus Configurator
english.LaprdusConfiguratorComment=Configure Laprdus settings
english.LaprdusWebsiteName=Laprdus Website
english.LaprdusWebsiteComment=Visit Laprdus website
english.LaprdusUninstallName=Uninstall Laprdus
english.LaprdusUninstallComment=Remove Laprdus from your computer
english.LaprdusOldVersionFound=A previous version of Laprdus is already installed. Do you want to uninstall it before continuing?%n%nClick Yes to uninstall the previous version or No to cancel installation.
english.LaprdusUpgradeFound=A previous version of Laprdus is already installed. The installer will upgrade your existing installation.%n%nClick Yes to continue with the upgrade or No to cancel.
english.LaprdusInstallNvdaAddon=Install the Laprdus add-on for NVDA
; Slovenian (the messages of Setup itself are Inno Setup's own translation)
slovenian.LaprdusDesktopShortcut=Ustvari bližnjico na namizju
slovenian.LaprdusAdditionalOptions=Dodatne možnosti:
slovenian.LaprdusConfiguratorName=Konfigurator Laprdus
slovenian.LaprdusConfiguratorComment=Prilagodite nastavitve Laprdusa
slovenian.LaprdusWebsiteName=Spletno mesto Laprdus
slovenian.LaprdusWebsiteComment=Obiščite spletno mesto Laprdus
slovenian.LaprdusUninstallName=Odstrani Laprdus
slovenian.LaprdusUninstallComment=Odstranite Laprdus iz računalnika
slovenian.LaprdusOldVersionFound=Prejšnja različica programa Laprdus je že nameščena. Ali jo želite odstraniti, preden nadaljujete?%n%nKliknite Da, če želite odstraniti prejšnjo različico, ali Ne, če želite preklicati namestitev.
slovenian.LaprdusUpgradeFound=Prejšnja različica programa Laprdus je že nameščena. Namestitveni program bo nadgradil obstoječo namestitev.%n%nKliknite Da, če želite nadaljevati nadgradnjo, ali Ne, če želite preklicati.
slovenian.LaprdusInstallNvdaAddon=Namesti dodatek Laprdus za NVDA
; Polish (the messages of Setup itself are Inno Setup's own translation)
polish.LaprdusDesktopShortcut=Utwórz skrót na pulpicie
polish.LaprdusAdditionalOptions=Dodatkowe opcje:
polish.LaprdusConfiguratorName=Konfigurator Laprdus
polish.LaprdusConfiguratorComment=Dostosuj ustawienia programu Laprdus
polish.LaprdusWebsiteName=Witryna Laprdus
polish.LaprdusWebsiteComment=Odwiedź witrynę Laprdus
polish.LaprdusUninstallName=Odinstaluj Laprdus
polish.LaprdusUninstallComment=Usuń program Laprdus z komputera
polish.LaprdusOldVersionFound=Poprzednia wersja programu Laprdus jest już zainstalowana. Czy chcesz ją odinstalować przed kontynuowaniem?%n%nKliknij Tak, aby odinstalować poprzednią wersję, lub Nie, aby anulować instalację.
polish.LaprdusUpgradeFound=Poprzednia wersja programu Laprdus jest już zainstalowana. Instalator zaktualizuje istniejącą instalację.%n%nKliknij Tak, aby kontynuować aktualizację, lub Nie, aby anulować.
polish.LaprdusInstallNvdaAddon=Zainstaluj dodatek Laprdus dla NVDA

[Files]
; ============================================================================
; The programs, in two builds: for Windows 10 and later (dist\windows-x64,
; dist\windows-x86; cargo xtask windows) and for Windows 7 SP1, 8 and 8.1
; (dist\windows-legacy-x64, dist\windows-legacy-x86; cargo xtask
; windows-legacy). Setup installs the one for the Windows it runs on, under
; the same names, so the registry entries and the shortcuts are the same.
; ============================================================================
; DLLs - both architectures in same directory
; 32-bit DLL - always installed (for 32-bit apps like NVDA). Registering a
; driver (regserver) writes its voice tokens; 32bit registers laprd32.dll in
; a 32-bit process, so its tokens go to the 32-bit registry view.
Source: "..\..\dist\windows-x86\laprd32.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 32bit; Check: IsModernWindows
Source: "..\..\dist\windows-legacy-x86\laprd32.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 32bit; Check: IsLegacyWindows
; 64-bit DLL - only on 64-bit Windows
Source: "..\..\dist\windows-x64\laprd64.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 64bit; Check: Is64BitInstallMode and IsModernWindows
Source: "..\..\dist\windows-legacy-x64\laprd64.dll"; DestDir: "{app}"; Flags: ignoreversion regserver 64bit; Check: Is64BitInstallMode and IsLegacyWindows

; CLI executable (self-contained in both architectures)
Source: "..\..\dist\windows-x64\laprdus.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: Is64BitInstallMode and IsModernWindows
Source: "..\..\dist\windows-x86\laprdus.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: (not Is64BitInstallMode) and IsModernWindows
Source: "..\..\dist\windows-legacy-x64\laprdus.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: Is64BitInstallMode and IsLegacyWindows
Source: "..\..\dist\windows-legacy-x86\laprdus.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: (not Is64BitInstallMode) and IsLegacyWindows

; Configuration GUI
Source: "..\..\dist\windows-x64\laprdgui.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: Is64BitInstallMode and IsModernWindows
Source: "..\..\dist\windows-x86\laprdgui.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: (not Is64BitInstallMode) and IsModernWindows
Source: "..\..\dist\windows-legacy-x64\laprdgui.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: Is64BitInstallMode and IsLegacyWindows
Source: "..\..\dist\windows-legacy-x86\laprdgui.exe"; DestDir: "{app}"; Flags: ignoreversion; Check: (not Is64BitInstallMode) and IsLegacyWindows

; ============================================================================
; Voice data - in separate voices subdirectory
; ============================================================================
Source: "..\..\data\voices\Josip.bin"; DestDir: "{app}\voices"; Flags: ignoreversion

; ============================================================================
; Dictionary - in separate dictionaries subdirectory
; ============================================================================
; Every staged dictionary: internal.json, spelling.json and emoji.json for
; every language, and those of single languages (internal_sl.json,
; emoji_sl.json; 2026-12-01). The pronunciation dictionary was installed as
; dictionary.json before; the driver reads that name only when internal.json
; is missing, and [InstallDelete] clears the folder first.
Source: "..\..\data\dictionary\*.json"; DestDir: "{app}\dictionaries"; Flags: ignoreversion

; ============================================================================
; The NVDA add-on, for the checkbox on the last page ([Run]); it stays in the
; install directory, so it can also be installed later by opening it.
; Build it first: cd src/platform/windows/nvda && scons
; ============================================================================
Source: "..\..\src\platform\windows\nvda\laprdus-{#AddonVersion}.nvda-addon"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
; Remove old voice data files from root directory (pre-1.0.0 structure)
Type: files; Name: "{app}\Josip.bin"
Type: files; Name: "{app}\Vlado.bin"
; Remove old dictionary files from root directory (pre-1.0.0 structure)
Type: files; Name: "{app}\dictionary.json"
Type: files; Name: "{app}\spelling.json"
Type: files; Name: "{app}\emoji.json"
; Vlado was removed on 2026-12-01 (a saved Vlado speaks as Josip)
Type: files; Name: "{app}\voices\Vlado.bin"
; The bundled dictionaries: the set is installed anew (dictionary.json of an
; earlier version, a language's file that is no longer shipped)
Type: files; Name: "{app}\dictionaries\*.json"
; Remove old "LaprdusTTS" directory contents during upgrade (directory renamed to "Laprdus")
Type: files; Name: "{commonpf}\LaprdusTTS\laprd32.dll"
Type: files; Name: "{commonpf}\LaprdusTTS\laprd64.dll"
Type: files; Name: "{commonpf}\LaprdusTTS\laprdus.exe"
Type: files; Name: "{commonpf}\LaprdusTTS\laprdus.dll"
Type: files; Name: "{commonpf}\LaprdusTTS\laprdgui.exe"
Type: files; Name: "{commonpf}\LaprdusTTS\voices\Josip.bin"
Type: files; Name: "{commonpf}\LaprdusTTS\voices\Vlado.bin"
Type: filesandordirs; Name: "{commonpf}\LaprdusTTS\voices"
Type: files; Name: "{commonpf}\LaprdusTTS\dictionaries\dictionary.json"
Type: files; Name: "{commonpf}\LaprdusTTS\dictionaries\spelling.json"
Type: files; Name: "{commonpf}\LaprdusTTS\dictionaries\emoji.json"
Type: filesandordirs; Name: "{commonpf}\LaprdusTTS\dictionaries"
Type: dirifempty; Name: "{commonpf}\LaprdusTTS"

[Registry]
; ============================================================================
; 32-bit COM CLSID registration
; HKCR32 targets WOW6432Node\CLSID on 64-bit Windows
; ============================================================================
Root: HKCR32; Subkey: "CLSID\{{{#CLSID}}"; ValueType: string; ValueName: ""; ValueData: "LaprdusTTS"; Flags: uninsdeletekey
Root: HKCR32; Subkey: "CLSID\{{{#CLSID}}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\laprd32.dll"
Root: HKCR32; Subkey: "CLSID\{{{#CLSID}}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Both"

; ============================================================================
; 64-bit COM CLSID registration (only on 64-bit Windows)
; ============================================================================
Root: HKCR; Subkey: "CLSID\{{{#CLSID}}"; ValueType: string; ValueName: ""; ValueData: "LaprdusTTS"; Flags: uninsdeletekey; Check: Is64BitInstallMode
Root: HKCR; Subkey: "CLSID\{{{#CLSID}}\InprocServer32"; ValueType: string; ValueName: ""; ValueData: "{app}\laprd64.dll"; Check: Is64BitInstallMode
Root: HKCR; Subkey: "CLSID\{{{#CLSID}}\InprocServer32"; ValueType: string; ValueName: "ThreadingModel"; ValueData: "Both"; Check: Is64BitInstallMode

; ============================================================================
; Voice tokens of earlier versions (one per voice, then one per language):
; removed on every install, upgrade and repair before the drivers write this
; version's. The [Code] section also sweeps any other token that points at
; our CLSID.
; ============================================================================
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusJosip"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusVlado"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusDetence"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusBaba"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusDjed"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusZvonko"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusStojan"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusMirsad"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusOrguljas"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusKlapa"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusTrubac"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusHarmonikas"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSevdalija"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSazlija"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusPjevac"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusPevac"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSolist"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusBecarac"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\Laprdus"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusTTS"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusDjedo"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusCroatian"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSerbian"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusBosnian"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSlovenian"; Flags: deletekey
Root: HKLM32; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusPolish"; Flags: deletekey
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusJosip"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusVlado"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusDetence"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusBaba"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusDjed"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusZvonko"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusStojan"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusMirsad"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusOrguljas"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusKlapa"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusTrubac"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusHarmonikas"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSevdalija"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSazlija"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusPjevac"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusPevac"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSolist"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusBecarac"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\Laprdus"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusTTS"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusDjedo"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusCroatian"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSerbian"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusBosnian"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusSlovenian"; Flags: deletekey; Check: Is64BitInstallMode
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Speech\Voices\Tokens\LaprdusPolish"; Flags: deletekey; Check: Is64BitInstallMode

[Tasks]
; Optional desktop shortcut
Name: "desktopicon"; Description: "{cm:LaprdusDesktopShortcut}"; GroupDescription: "{cm:LaprdusAdditionalOptions}"; Flags: unchecked

[Icons]
; Start Menu shortcuts - always recreate on reinstall
Name: "{group}\{cm:LaprdusConfiguratorName}"; Filename: "{app}\laprdgui.exe"; Comment: "{cm:LaprdusConfiguratorComment}"
Name: "{group}\{cm:LaprdusWebsiteName}"; Filename: "https://hrvojekatic.com/laprdus"; Comment: "{cm:LaprdusWebsiteComment}"
Name: "{group}\{cm:LaprdusUninstallName}"; Filename: "{uninstallexe}"; Comment: "{cm:LaprdusUninstallComment}"
; Desktop shortcut (optional)
Name: "{commondesktop}\{cm:LaprdusConfiguratorName}"; Filename: "{app}\laprdgui.exe"; Comment: "{cm:LaprdusConfiguratorComment}"; Tasks: desktopicon

[Run]
; A checkbox on the last page: hand the add-on to NVDA, which asks whether to
; install it, as when the file is opened by hand. Offered only where NVDA is
; installed; opened as the user who started Setup, not as the administrator
; Setup runs as, so it reaches that user's NVDA; never in a silent install.
Filename: "{app}\laprdus-{#AddonVersion}.nvda-addon"; Description: "{cm:LaprdusInstallNvdaAddon}"; Flags: postinstall shellexec nowait skipifsilent runasoriginaluser; Check: NvdaInstalled

[Code]
// Windows 7, 8 and 8.1: Rust's ordinary Windows targets need Windows 10, so
// these systems get the programs built for them (cargo xtask windows-legacy).
// Setup's own MinVersion refuses anything older than Windows 7 SP1.
function IsLegacyWindows(): Boolean;
var
  Version: TWindowsVersion;
begin
  GetWindowsVersionEx(Version);
  Result := Version.Major < 10;
end;

function IsModernWindows(): Boolean;
begin
  Result := not IsLegacyWindows();
end;

// An installed NVDA registers the .nvda-addon file type; a portable copy
// registers nothing, and without the file type there is nothing to open the
// add-on with.
function NvdaInstalled(): Boolean;
begin
  Result := RegKeyExists(HKEY_CLASSES_ROOT, '.nvda-addon');
end;

// Get the uninstall string from registry
function GetUninstallString(): String;
var
  sUnInstPath: String;
  sUnInstallString: String;
begin
  // Note: In Pascal code, { does NOT need escaping (unlike .iss file sections)
  sUnInstPath := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F}_is1';
  sUnInstallString := '';
  // Check 64-bit registry first (for 64-bit installations)
  if not RegQueryStringValue(HKLM64, sUnInstPath, 'UninstallString', sUnInstallString) then
    // Then check 32-bit registry
    if not RegQueryStringValue(HKLM32, sUnInstPath, 'UninstallString', sUnInstallString) then
      // Finally check current user
      RegQueryStringValue(HKCU, sUnInstPath, 'UninstallString', sUnInstallString);
  Result := sUnInstallString;
end;

// Check if this is an upgrade (previous version exists)
function IsUpgrade(): Boolean;
begin
  Result := (GetUninstallString() <> '');
end;

// Uninstall previous version silently
function UnInstallOldVersion(): Integer;
var
  sUnInstallString: String;
  iResultCode: Integer;
begin
  Result := 0;
  sUnInstallString := GetUninstallString();
  if sUnInstallString <> '' then begin
    sUnInstallString := RemoveQuotes(sUnInstallString);
    if Exec(sUnInstallString, '/SILENT /NORESTART /SUPPRESSMSGBOXES', '', SW_HIDE, ewWaitUntilTerminated, iResultCode) then
      Result := 3
    else
      Result := 2;
  end else
    Result := 1;
end;

// Remove every SAPI5 voice token under RootKey that points at our CLSID:
// tokens of earlier versions (one per language, one per voice before that,
// under names that may no longer be known here) and of this one. Before the
// files are written; registering the drivers then writes this version's.
procedure RemoveLaprdusTokens(RootKey: Integer);
var
  Tokens: String;
  Names: TArrayOfString;
  Clsid: String;
  I: Integer;
begin
  Tokens := 'SOFTWARE\Microsoft\Speech\Voices\Tokens';
  if not RegGetSubkeyNames(RootKey, Tokens, Names) then
    Exit;
  for I := 0 to GetArrayLength(Names) - 1 do
  begin
    Clsid := '';
    if RegQueryStringValue(RootKey, Tokens + '\' + Names[I], 'CLSID', Clsid) then
    begin
      if CompareText(Clsid, '{D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F}') = 0 then
      begin
        Log('Removing Laprdus voice token ' + Names[I]);
        RegDeleteKeyIncludingSubkeys(RootKey, Tokens + '\' + Names[I]);
      end;
    end;
  end;
end;

procedure RemoveAllLaprdusTokens();
begin
  RemoveLaprdusTokens(HKLM32);
  if IsWin64 then
    RemoveLaprdusTokens(HKLM64);
end;

// One old token key and the token of this version that replaces it.
procedure AddToken(var Olds: TArrayOfString; var News: TArrayOfString; OldKey: String; NewKey: String);
var
  N: Integer;
begin
  N := GetArrayLength(Olds);
  SetArrayLength(Olds, N + 1);
  SetArrayLength(News, N + 1);
  Olds[N] := '\' + OldKey;
  News[N] := '\' + NewKey;
end;

// The voice a user chose as Windows' default voice (Control Panel, Speech)
// when it was a token of an earlier version moves to the token of this
// version for the same voice, in the language it spoke: 1.0's
// "...\LaprdusJosip" is "...\Laprdus_101_hr_josip", the language tokens of
// October and November 2026 ("...\LaprdusCroatian") the language's Zvonko.
// The pairs are OLD_TOKENS of src/platform/windows/sapi5/src/tokens.rs, whose
// test checks that this list is the same. A choice of another voice is left
// alone.
procedure MoveDefaultVoice(RootKey: Integer);
var
  Key: String;
  Id: String;
  Olds: TArrayOfString;
  News: TArrayOfString;
  I: Integer;
begin
  Key := 'Software\Microsoft\Speech\Voices';
  if not RegQueryStringValue(RootKey, Key, 'DefaultTokenId', Id) then
    Exit;
  AddToken(Olds, News, 'LaprdusJosip', 'Laprdus_101_hr_josip');
  AddToken(Olds, News, 'LaprdusVlado', 'Laprdus_201_sr_josip');
  AddToken(Olds, News, 'LaprdusDetence', 'Laprdus_102_hr_detence');
  AddToken(Olds, News, 'LaprdusBaba', 'Laprdus_103_hr_baba');
  AddToken(Olds, News, 'LaprdusDjedo', 'Laprdus_204_sr_djedo');
  AddToken(Olds, News, 'LaprdusDjed', 'Laprdus_204_sr_djedo');
  AddToken(Olds, News, 'LaprdusZvonko', 'Laprdus_100_hr_zvonko');
  AddToken(Olds, News, 'LaprdusStojan', 'Laprdus_206_sr_stojan');
  AddToken(Olds, News, 'LaprdusMirsad', 'Laprdus_307_bs_mirsad');
  AddToken(Olds, News, 'LaprdusOrguljas', 'Laprdus_108_hr_orguljas');
  AddToken(Olds, News, 'LaprdusKlapa', 'Laprdus_109_hr_dalmacija_klapa');
  AddToken(Olds, News, 'LaprdusTrubac', 'Laprdus_210_sr_trubac');
  AddToken(Olds, News, 'LaprdusHarmonikas', 'Laprdus_211_sr_harmonikas');
  AddToken(Olds, News, 'LaprdusSevdalija', 'Laprdus_312_bs_sevdalija');
  AddToken(Olds, News, 'LaprdusSazlija', 'Laprdus_313_bs_sazlija');
  AddToken(Olds, News, 'LaprdusPjevac', 'Laprdus_114_hr_lika_velebit');
  AddToken(Olds, News, 'LaprdusPevac', 'Laprdus_215_sr_solunac');
  AddToken(Olds, News, 'LaprdusSolist', 'Laprdus_316_bs_sarajevo_bembasa');
  AddToken(Olds, News, 'LaprdusBecarac', 'Laprdus_117_hr_becarac');
  AddToken(Olds, News, 'LaprdusCroatian', 'Laprdus_100_hr_zvonko');
  AddToken(Olds, News, 'LaprdusSerbian', 'Laprdus_200_sr_zvonko');
  AddToken(Olds, News, 'LaprdusBosnian', 'Laprdus_300_bs_zvonko');
  AddToken(Olds, News, 'LaprdusSlovenian', 'Laprdus_400_sl_zvonko');
  AddToken(Olds, News, 'LaprdusPolish', 'Laprdus_500_pl_zvonko');
  for I := 0 to GetArrayLength(Olds) - 1 do
  begin
    if CompareText(Copy(Id, Length(Id) - Length(Olds[I]) + 1, Length(Olds[I])), Olds[I]) = 0 then
    begin
      Id := Copy(Id, 1, Length(Id) - Length(Olds[I])) + News[I];
      Log('Default SAPI5 voice moved to ' + Id);
      RegWriteStringValue(RootKey, Key, 'DefaultTokenId', Id);
      Exit;
    end;
  end;
end;

// Before the files and registry entries are written (install, upgrade and
// repair alike): drop the voice tokens of earlier versions and of this one;
// registering the drivers writes this version's afterwards. After it, a
// default voice of an earlier version's token moves to this version's.
procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    RemoveAllLaprdusTokens();
  if CurStep = ssPostInstall then
    MoveDefaultVoice(HKEY_CURRENT_USER);
end;

// On uninstall: unregistering the drivers removes their tokens; this drops
// any an earlier version left behind.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RemoveAllLaprdusTokens();
end;

function InitializeSetup(): Boolean;
var
  InstallDir: String;
begin
  Result := True;
  // Check for previous installation via registry
  if IsUpgrade() then
  begin
    // Inform the user about upgrade - but don't call uninstaller!
    // InnoSetup will overwrite files and update registry entries.
    // CloseApplications=force will handle any locked files.
    // NOT calling UnInstallOldVersion() prevents Start Menu shortcuts from disappearing.
    if MsgBox(CustomMessage('LaprdusUpgradeFound'), mbConfirmation, MB_YESNO) = IDNO then
    begin
      Result := False;
      Exit;
    end;
  end
  else
  begin
    // No registry entry found - check if there's an orphaned empty folder
    // and remove it to avoid confusing "folder exists" warning
    // Check both new "Laprdus" and old "LaprdusTTS" folder names
    InstallDir := ExpandConstant('{commonpf}\Laprdus');
    if DirExists(InstallDir) then
    begin
      // Try to remove if empty (will fail silently if not empty, which is fine)
      RemoveDir(InstallDir);
    end;
    // Also check and clean up old "LaprdusTTS" folder if empty
    InstallDir := ExpandConstant('{commonpf}\LaprdusTTS');
    if DirExists(InstallDir) then
    begin
      RemoveDir(InstallDir);
    end;
  end;
end;
