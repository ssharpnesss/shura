!macro NSIS_HOOK_POSTINSTALL
  nsExec::Exec '"$INSTDIR\shura-hook.exe" restore'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    nsExec::Exec '"$INSTDIR\shura-hook.exe" uninstall --mark'
    Pop $0
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  ${If} $DeleteAppDataCheckboxState = 1
  ${AndIf} $UpdateMode <> 1
    SetShellVarContext current
    RmDir /r "$APPDATA\shura"
  ${EndIf}
!macroend
