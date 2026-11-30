; Installer hooks for the Tauri NSIS bundle (bundle.windows.nsis.installerHooks).
;
; This product was called "codepack" before it was renamed to "homedeck". The old
; installer registered itself per user under
;   HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall\codepack
; (the key is the old productName), so installing homedeck next to it left two programs
; and two sets of shortcuts. Before copying anything, remove that installation.
;
; Only the program is removed: the uninstaller runs silently (/S), which leaves its
; "delete the application data" option off, and user data is migrated by homedeck itself
; from the codepack folders on first start. Every failure here is swallowed - a missing
; entry, a missing uninstaller or a failed uninstall must never stop the new install.

; Overridable only so the hook can be exercised against a throwaway registry key.
!ifndef CODEPACK_UNINSTKEY
  !define CODEPACK_UNINSTKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\codepack"
!endif

!macro NSIS_HOOK_PREINSTALL
  Push $R0
  Push $R1
  Push $R2
  Push $R3

  ReadRegStr $R0 HKCU "${CODEPACK_UNINSTKEY}" "UninstallString"
  StrCmp $R0 "" homedeck_old_done

  ; The value is the quoted path of uninstall.exe.
  StrCpy $R1 $R0 1
  StrCmp $R1 '"' 0 +3
    StrCpy $R0 $R0 "" 1
    StrCpy $R0 $R0 -1
  IfFileExists "$R0" 0 homedeck_old_done

  ; The folder holding the uninstaller. `_?=` makes the uninstaller run in place and
  ; ExecWait really wait; without it NSIS copies it to a temp folder and returns at once.
  StrLen $R2 $R0
  homedeck_old_parent:
    IntOp $R2 $R2 - 1
    StrCmp $R2 0 homedeck_old_done
    StrCpy $R3 $R0 1 $R2
    StrCmp $R3 "\" 0 homedeck_old_parent
  StrCpy $R3 $R0 $R2

  ClearErrors
  ExecWait '"$R0" /S _?=$R3'
  ; In-place mode leaves the uninstaller and its folder behind.
  Delete "$R0"
  RMDir "$R3"

  homedeck_old_done:
  Pop $R3
  Pop $R2
  Pop $R1
  Pop $R0
!macroend

!macro NSIS_HOOK_POSTINSTALL
!macroend

!macro NSIS_HOOK_PREUNINSTALL
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
!macroend
