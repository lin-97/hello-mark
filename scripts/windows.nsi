Unicode true
!define APP "HelloMark"
!define UNINSTALL "Software\Microsoft\Windows\CurrentVersion\Uninstall\app.hellomd.desktop"
Name "${APP}"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\${APP}"
RequestExecutionLevel user
SetCompressor /SOLID lzma
Icon "..\assets\HelloMark.ico"
UninstallIcon "..\assets\HelloMark.ico"

!include "MUI2.nsh"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "Install"
    SetOutPath "$INSTDIR"
    File "/oname=${APP}.exe" "${BINARY}"
    File "..\LICENSE"
    File "..\LICENSE-LUCIDE"
    WriteRegStr HKCU "Software\Classes\HelloMark.Markdown" "" "Markdown"
    WriteRegStr HKCU "Software\Classes\HelloMark.Markdown\shell\open\command" "" '"$INSTDIR\${APP}.exe" "%1"'
    WriteRegStr HKCU "Software\Classes\.md\OpenWithProgids" "HelloMark.Markdown" ""
    WriteRegStr HKCU "Software\Classes\.markdown\OpenWithProgids" "HelloMark.Markdown" ""
    WriteRegStr HKCU "Software\Classes\.mdown\OpenWithProgids" "HelloMark.Markdown" ""
    WriteUninstaller "$INSTDIR\Uninstall.exe"
    CreateShortCut "$SMPROGRAMS\${APP}.lnk" "$INSTDIR\${APP}.exe"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayName" "${APP}"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKCU "${UNINSTALL}" "DisplayIcon" "$INSTDIR\${APP}.exe"
    WriteRegStr HKCU "${UNINSTALL}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
    WriteRegDWORD HKCU "${UNINSTALL}" "NoModify" 1
    WriteRegDWORD HKCU "${UNINSTALL}" "NoRepair" 1
SectionEnd

Section "Uninstall"
    Delete "$SMPROGRAMS\${APP}.lnk"
    Delete "$INSTDIR\${APP}.exe"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\LICENSE-LUCIDE"
    Delete "$INSTDIR\Uninstall.exe"
    RMDir "$INSTDIR"
    DeleteRegValue HKCU "Software\Classes\.md\OpenWithProgids" "HelloMark.Markdown"
    DeleteRegValue HKCU "Software\Classes\.markdown\OpenWithProgids" "HelloMark.Markdown"
    DeleteRegValue HKCU "Software\Classes\.mdown\OpenWithProgids" "HelloMark.Markdown"
    DeleteRegKey HKCU "Software\Classes\HelloMark.Markdown"
    DeleteRegKey HKCU "${UNINSTALL}"
SectionEnd
