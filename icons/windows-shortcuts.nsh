; Give the shell a dedicated icon path so it refreshes icons from older builds.
!macro RefreshEnquadraeShortcut LINK
  !insertmacro IsShortcutTarget "${LINK}" "$INSTDIR\${MAINBINARYNAME}.exe"
  Pop $ShortcutTargetMatches
  ${If} $ShortcutTargetMatches = 1
    CreateShortCut "${LINK}" "$INSTDIR\${MAINBINARYNAME}.exe" "" "$INSTDIR\enquadrae-lilas.ico" 0
    !insertmacro SetLnkAppUserModelId "${LINK}"
    System::Call 'shell32::SHChangeNotify(i 0x2000, i 0x1005, w "${LINK}", p 0)'
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  !if "${STARTMENUFOLDER}" != ""
    !insertmacro RefreshEnquadraeShortcut "$SMPROGRAMS\$AppStartMenuFolder\${PRODUCTNAME}.lnk"
  !endif
  !insertmacro RefreshEnquadraeShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk"
  !insertmacro RefreshEnquadraeShortcut "$DESKTOP\${PRODUCTNAME}.lnk"
  System::Call 'shell32::SHChangeNotify(i 0x08000000, i 0x1000, p 0, p 0)'
!macroend
