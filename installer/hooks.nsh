; TidyTag's NSIS hooks (tauri.conf.json bundle.windows.nsis.installerHooks), included at the top
; of installer\tidytag.nsi. 2.0 replaces 1.2: the Inno Setup install is removed first, and the
; Explorer menu ("Open in TidyTag") is kept as the user had it, or turned on for a first install
; (1.2's setup had that option checked by default). The menu itself is written by TidyTag.exe
; --explorer-menu=on|off, as 1.2's setup did. Nothing here touches %LOCALAPPDATA%\TidyTag.

!define TT_V12KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F1E9C2A-4B7D-4E59-9D3A-2C8B1F0E7A41}_is1"
!define TT_MENUKEY "Software\Classes\Directory\shell\TidyTag\command"

Var TTMenuWasOn
Var TTFresh
Var TTUninst
Var TTPath
Var TTCh
Var TTWait
Var TTMsg

; 1.2's uninstaller (HKCU for a per-user install, HKLM for "all users") into $TTUninst, unquoted
!macro TT_FIND12
  StrCpy $TTUninst ""
  ReadRegStr $TTUninst HKCU "${TT_V12KEY}" "UninstallString"
  ${If} $TTUninst == ""
    SetRegView 64
    ReadRegStr $TTUninst HKLM "${TT_V12KEY}" "UninstallString"
    SetRegView lastused
  ${EndIf}
  StrCpy $TTCh $TTUninst 1
  ${If} $TTCh == '"'
    StrCpy $TTUninst $TTUninst "" 1
    StrCpy $TTUninst $TTUninst -1
  ${EndIf}
!macroend

!macro TT_MSG_NOT_REMOVED
  StrCpy $TTMsg "TidyTag 1.2 could not be removed. Uninstall it under Settings > Apps, then run this setup again."
  ${If} $LANGUAGE == 1030
    StrCpy $TTMsg "TidyTag 1.2 kunne ikke fjernes. Afinstallér det under Indstillinger > Apps, og kør så installationen igen."
  ${ElseIf} $LANGUAGE == 1031
    StrCpy $TTMsg "TidyTag 1.2 konnte nicht entfernt werden. Deinstallieren Sie es unter Einstellungen > Apps und starten Sie dieses Setup erneut."
  ${ElseIf} $LANGUAGE == 1036
    StrCpy $TTMsg "TidyTag 1.2 n'a pas pu être supprimé. Désinstallez-le dans Paramètres > Applications, puis relancez cette installation."
  ${ElseIf} $LANGUAGE == 1040
    StrCpy $TTMsg "Impossibile rimuovere TidyTag 1.2. Disinstallalo da Impostazioni > App, poi esegui di nuovo questa installazione."
  ${ElseIf} $LANGUAGE == 1053
    StrCpy $TTMsg "TidyTag 1.2 kunde inte tas bort. Avinstallera det under Inställningar > Appar och kör sedan installationen igen."
  ${ElseIf} $LANGUAGE == 1034
    StrCpy $TTMsg "No se pudo quitar TidyTag 1.2. Desinstálalo en Configuración > Aplicaciones y vuelve a ejecutar esta instalación."
  ${EndIf}
  MessageBox MB_ICONSTOP|MB_OK "$TTMsg" /SD IDOK
!macroend

; What the Explorer menu is when the setup starts: from .onInit (a TidyTag change in
; tidytag.nsi), as Tauri's reinstall page runs the old uninstaller, which removes the menu,
; before PREINSTALL; and 1.2's uninstaller removes it too.
!macro TT_NOTE_MENU
  StrCpy $TTMenuWasOn 0
  ReadRegStr $TTCh HKCU "${TT_MENUKEY}" ""
  ${If} $TTCh != ""
    StrCpy $TTMenuWasOn 1
  ${EndIf}
  ; an earlier 2.x is still installed: Tauri's uninstaller keeps its install location key, so
  ; the exe must be there too (1.2 is checked in PREINSTALL)
  StrCpy $TTFresh 1
  ReadRegStr $TTPath HKCU "${MANUPRODUCTKEY}" ""
  ${If} $TTPath != ""
  ${AndIf} ${FileExists} "$TTPath\${MAINBINARYNAME}.exe"
    StrCpy $TTFresh 0
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro TT_FIND12
  ${If} $TTUninst != ""
    StrCpy $TTFresh 0 ; an upgrade from 1.2: its menu choice was noted in .onInit
    ${If} ${FileExists} "$TTUninst"
      ; ShellExecute, so an "all users" install can ask for administrator rights
      ExecShellWait "" "$TTUninst" "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART" SW_HIDE
      ; Inno's unins000.exe relaunches itself from Temp and returns at once; it deletes
      ; TidyTag.exe, the same name as 2.0's, so wait until it has removed itself
      StrCpy $TTPath $TTUninst
      StrCpy $TTWait 0
      ${DoWhile} ${FileExists} "$TTPath"
        ${If} $TTWait >= 120
          ${ExitDo}
        ${EndIf}
        Sleep 500
        IntOp $TTWait $TTWait + 1
      ${Loop}
      !insertmacro TT_FIND12
      ${If} $TTUninst != ""
      ${OrIf} ${FileExists} "$TTPath"
        !insertmacro TT_MSG_NOT_REMOVED
        Abort
      ${EndIf}
    ${Else}
      ; 1.2's folder was deleted by hand: only its entry in Apps is left (a per-user one is
      ; removed; an "all users" one needs administrator rights and stays)
      DeleteRegKey HKCU "${TT_V12KEY}"
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $TTMenuWasOn == 1
  ${OrIf} $TTFresh == 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --explorer-menu=on'
  ${EndIf}
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ; an update runs the old uninstaller first: the menu stays, and the new exe rewrites it
  ${If} $UpdateMode <> 1
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --explorer-menu=off'
  ${EndIf}
!macroend
