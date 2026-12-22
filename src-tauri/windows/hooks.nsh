; VIRO can run without a window, next to the clock, so closing its window no longer
; ends it. The single instance plugin keeps a hidden window for as long as VIRO
; runs, in every version. WM_QUIT (0x0012) to the thread of that window ends VIRO
; the normal way, so it saves its state. Then wait until it and its administrator
; process are gone. If that does not work, the installer's own check still runs.
!macro VIRO_CLOSE
  !define VIRO_ID ${__LINE__}
  FindWindow $0 "${BUNDLEID}-sic" "${BUNDLEID}-siw"
  ${If} $0 <> 0
    ${If} $PassiveMode <> 1
      MessageBox MB_OKCANCEL|MB_ICONINFORMATION "VIRO is open. Choose OK to close it and continue." /SD IDOK IDOK viro_close_${VIRO_ID}
      Abort
    ${EndIf}
    viro_close_${VIRO_ID}:
    System::Call "user32::GetWindowThreadProcessId(p r0, p 0) i .r1"
    System::Call "user32::PostThreadMessageW(i r1, i 0x12, p 0, p 0)"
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
; The scheduled task and the start entry would point at a program that is gone,
; so they go also when the other changes are kept.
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
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" restore --own' $0
  ${EndIf}
!macroend
