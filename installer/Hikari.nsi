Unicode true
Target amd64-unicode
RequestExecutionLevel user
ManifestDPIAware true
SetCompressor /SOLID lzma
!include "MUI2.nsh"
!include "Sections.nsh"
!include "LogicLib.nsh"
!define VERSION "1.0.0"
!define RUN "Software\Microsoft\Windows\CurrentVersion\Run"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\HikariTray"
!define HIKARI_CMD '"$INSTDIR\Hikari.exe" --background'
!define MUI_ICON "Hikari.ico"
!define MUI_UNICON "Hikari.ico"
Name "Hikari"
Caption "Hikari ${VERSION} Setup"
OutFile "..\target\HikariSetup.exe"
InstallDir "$LOCALAPPDATA\Programs\Hikari"
VIProductVersion "1.0.0.0"
VIAddVersionKey "ProductName" "Hikari"
VIAddVersionKey "FileDescription" "Hikari Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Hikari contributors"
!define MUI_COMPONENTSPAGE_TEXT_TOP "Choose how you want to use Hikari. Setup installs Hikari for your Windows account without administrator access."
!define MUI_COMPONENTSPAGE_SMALLDESC
!define MUI_FINISHPAGE_TITLE "Hikari is ready"
!define MUI_FINISHPAGE_TEXT "Open Hikari from the Start menu or the sun icon in the notification area.$\r$\n$\r$\nIf you previously disabled Hikari in Windows Startup Apps, enable it there to allow launch at sign-in."
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Hikari.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open Hikari"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

!macro RequireClosed
retry:
 FindWindow $0 "HikariTray"
 StrCmp $0 0 done
 MessageBox MB_RETRYCANCEL|MB_ICONINFORMATION "Hikari is running. Right-click its sun icon in the tray and select Quit Hikari. Then click Retry." /SD IDCANCEL IDRETRY retry
 SetErrorLevel 2
 Quit
done:
!macroend

Section "Hikari and Start menu shortcut" Main
 SectionIn RO
 SetShellVarContext current
 SetRegView 64
 !insertmacro RequireClosed
 SetOutPath "$INSTDIR"
 File /oname=Hikari.exe "..\target\x86_64-pc-windows-gnu\release\Hikari.exe"
 File "..\LICENSE"
 File "..\THIRD-PARTY.txt"
 ClearErrors
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 CreateShortcut "$SMPROGRAMS\Hikari.lnk" "$INSTDIR\Hikari.exe" "" "$INSTDIR\Hikari.exe" 0
 WriteRegStr HKCU "${UNKEY}" "DisplayName" "Hikari"
 WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
 WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\Hikari.exe"
 WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
 WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
 WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
 WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
 IfErrors 0 +2
 Abort "Could not complete installation for this user."
SectionEnd

Section "Launch at start-up" Login
 ; Only retire our own installed preview's exact sign-in command.
 ReadRegStr $0 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\LumaTray" "InstallLocation"
 ReadRegStr $1 HKCU "${RUN}" "Luma"
 ClearErrors
 WriteRegStr HKCU "${RUN}" "Hikari" '${HIKARI_CMD}'
 IfErrors 0 +2
 Abort "Windows could not register Hikari for sign-in."
 ${If} $0 == "$LOCALAPPDATA\Programs\Luma"
 ${AndIf} $1 == '"$LOCALAPPDATA\Programs\Luma\Luma.exe" --background'
   DeleteRegValue HKCU "${RUN}" "Luma"
 ${EndIf}
SectionEnd
Section /o "Desktop shortcut" Desktop
 CreateShortcut "$DESKTOP\Hikari.lnk" "$INSTDIR\Hikari.exe" "" "$INSTDIR\Hikari.exe" 0
 WriteRegDWORD HKCU "${UNKEY}" "DesktopShortcut" 1
SectionEnd
Section -Choices
 ${IfNot} ${SectionIsSelected} ${Login}
   ReadRegStr $0 HKCU "${RUN}" "Hikari"
   ${If} $0 == '${HIKARI_CMD}'
     DeleteRegValue HKCU "${RUN}" "Hikari"
   ${EndIf}
 ${EndIf}
 ${IfNot} ${SectionIsSelected} ${Desktop}
   ReadRegDWORD $0 HKCU "${UNKEY}" "DesktopShortcut"
   ${If} $0 == 1
     Delete "$DESKTOP\Hikari.lnk"
     DeleteRegValue HKCU "${UNKEY}" "DesktopShortcut"
   ${EndIf}
 ${EndIf}
 System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0, p 0, p 0)'
SectionEnd
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
 !insertmacro MUI_DESCRIPTION_TEXT ${Main} "Install the brightness tray app in your local Programs folder."
 !insertmacro MUI_DESCRIPTION_TEXT ${Login} "Start Hikari quietly in the tray when you sign in. Windows Startup Apps can override this choice."
 !insertmacro MUI_DESCRIPTION_TEXT ${Desktop} "Add a shortcut to Hikari on your desktop."
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Function .onInit
 SetShellVarContext current
 SetRegView 64
 StrCpy $INSTDIR "$LOCALAPPDATA\Programs\Hikari"
 ReadRegStr $0 HKCU "${RUN}" "Hikari"
 ${If} $0 != ""
   ${If} $0 != '${HIKARI_CMD}'
     MessageBox MB_ICONEXCLAMATION|MB_OK "Another startup command already uses the name Hikari. Setup will leave it unchanged." /SD IDOK
     !insertmacro UnselectSection ${Login}
     SectionSetFlags ${Login} ${SF_RO}
   ${EndIf}
 ${EndIf}
 ReadRegStr $0 HKCU "${UNKEY}" "InstallLocation"
 ${If} $0 == "$INSTDIR"
   ReadRegStr $1 HKCU "${RUN}" "Hikari"
   ${If} $1 == ""
     !insertmacro UnselectSection ${Login}
   ${EndIf}
   ReadRegDWORD $2 HKCU "${UNKEY}" "DesktopShortcut"
   ${If} $2 == 1
   ${AndIf} ${FileExists} "$DESKTOP\Hikari.lnk"
     !insertmacro SelectSection ${Desktop}
   ${EndIf}
 ${EndIf}
FunctionEnd

Section "Uninstall"
 SetShellVarContext current
 SetRegView 64
 !insertmacro RequireClosed
 ReadRegStr $0 HKCU "${RUN}" "Hikari"
 ${If} $0 == '${HIKARI_CMD}'
   DeleteRegValue HKCU "${RUN}" "Hikari"
 ${EndIf}
 Delete "$SMPROGRAMS\Hikari.lnk"
 ReadRegDWORD $0 HKCU "${UNKEY}" "DesktopShortcut"
 ${If} $0 == 1
   Delete "$DESKTOP\Hikari.lnk"
 ${EndIf}
 Delete "$INSTDIR\Hikari.exe"
 Delete "$INSTDIR\LICENSE"
 Delete "$INSTDIR\THIRD-PARTY.txt"
 Delete "$INSTDIR\Uninstall.exe"
 DeleteRegKey HKCU "${UNKEY}"
 RMDir "$INSTDIR"
SectionEnd
