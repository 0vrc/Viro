; Undo VIRO's changes before its files are removed. Upgrades also run the old
; uninstaller, with /UPDATE, and must leave the user's settings alone.
!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    MessageBox MB_YESNO|MB_ICONQUESTION "Restore all VIRO changes first?$\n$\nYes puts back the settings VIRO changed. No keeps them." /SD IDYES IDNO viro_keep_changes
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" restore --all' $0
    ${If} $0 <> 0
      MessageBox MB_YESNO|MB_ICONEXCLAMATION "Some changes could not be restored.$\n$\nUninstall anyway?" /SD IDNO IDYES viro_keep_changes
      Abort
    ${EndIf}
    viro_keep_changes:
  ${EndIf}
!macroend
