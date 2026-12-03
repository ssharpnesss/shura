!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\shura-hook.exe" restore'
  Pop $0
!macroend

; The "shura is running" check after this hook can still cancel the uninstall,
; so only save shura-hook.exe here: the hooks come off in POSTUNINSTALL.
!macro NSIS_HOOK_PREUNINSTALL
  InitPluginsDir
  CopyFiles /SILENT "$INSTDIR\shura-hook.exe" "$PLUGINSDIR"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$PLUGINSDIR\shura-hook.exe" uninstall --mark'
    Pop $0
  ${EndIf}
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\shura"
  ${EndIf}
!macroend
