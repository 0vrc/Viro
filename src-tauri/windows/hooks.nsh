; VIRO's administrator process ends by itself when the window closes. Windows then
; reports that it could not close that process, and the installer would give up.
; So close the window the normal way first, and wait until both are gone. If that
; does not work, the installer's own check still runs after this.
!macro VIRO_CLOSE
  !define VIRO_ID ${__LINE__}
  FindWindow $0 "Tauri Window" "${PRODUCTNAME}"
  ${If} $0 <> 0
    ${If} $PassiveMode <> 1
      MessageBox MB_OKCANCEL|MB_ICONINFORMATION "VIRO is open. Choose OK to close it and continue." /SD IDOK IDOK viro_close_${VIRO_ID}
      Abort
    ${EndIf}
    viro_close_${VIRO_ID}:
    SendMessage $0 ${WM_CLOSE} 0 0 /TIMEOUT=5000
    StrCpy $1 0
    viro_wait_${VIRO_ID}:
    nsis_tauri_utils::FindProcess "${MAINBINARYNAME}.exe"
    Pop $0
    ${If} $0 = 0
    ${AndIf} $1 < 50
      Sleep 200
      IntOp $1 $1 + 1
      Goto viro_wait_${VIRO_ID}
    ${EndIf}
  ${EndIf}
  !undef VIRO_ID
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro VIRO_CLOSE
!macroend

; Undo VIRO's changes before its files are removed. Upgrades also run the old
; uninstaller, with /UPDATE, and must leave the user's settings alone.
!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro VIRO_CLOSE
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
