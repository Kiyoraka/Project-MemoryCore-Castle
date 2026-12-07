; A client edition takes the public Castle's place (docs/editions.md). Before the edition's own
; files go in, its installer looks for the public Castle's per-user uninstall entry; when there is
; one it runs that Castle's own uninstaller quietly. The uninstaller closes the running Castle,
; deletes only the files it installed, its shortcuts and its start-up value, and keeps AppData:
; /DELETEAPPDATA is never passed, so the memory, keys and settings stay for the edition's first
; start to bring across (takeover.rs).
;
; scripts/edition-tools.mjs puts this file in an edition's overlay; the public Castle never has it.
; Tauri includes it before PRODUCTNAME is defined, so it names nothing of the edition, and it uses
; plain NSIS jumps rather than LogicLib.

!macro NSIS_HOOK_PREINSTALL
  Push $R6
  Push $R7
  Push $R8
  Push $R9

  ; $R6 the uninstall string, $R7 the install folder
  ReadRegStr $R6 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MemoryCore Castle" "UninstallString"
  ReadRegStr $R7 HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MemoryCore Castle" "InstallLocation"
  StrCmp $R6 "" takeover_done

  ; asked first, unless the installer runs silent (/S) or passive (/P, the updater's way)
  IfSilent takeover_go
  StrCmp $PassiveMode 1 takeover_go
  MessageBox MB_OKCANCEL|MB_ICONINFORMATION "MemoryCore Castle is on this PC. This edition takes its place: it will be closed and removed. Your memory, keys and settings come across when the edition first opens." IDOK takeover_go
  Abort
  takeover_go:

  ; the uninstaller's path without its quotes: a leading quote dropped, cut at the next one
  StrCpy $R8 $R6 1
  StrCmp $R8 '"' 0 takeover_program_plain
  StrCpy $R6 $R6 "" 1
  StrCpy $R9 0
  takeover_program_loop:
    StrCpy $R8 $R6 1 $R9
    StrCmp $R8 "" takeover_program_plain
    StrCmp $R8 '"' takeover_program_cut
    IntOp $R9 $R9 + 1
    Goto takeover_program_loop
  takeover_program_cut:
  StrCpy $R6 $R6 $R9
  takeover_program_plain:

  ; the install folder without its quotes, else the uninstaller's own folder
  StrCpy $R8 $R7 1
  StrCmp $R8 '"' 0 +2
  StrCpy $R7 $R7 "" 1
  StrCpy $R8 $R7 1 -1
  StrCmp $R8 '"' 0 +2
  StrCpy $R7 $R7 -1
  StrCpy $R8 $R7 1 -1
  StrCmp $R8 "\" 0 +2
  StrCpy $R7 $R7 -1
  StrCmp $R7 "" 0 takeover_folder_known
  ${GetParent} $R6 $R7
  takeover_folder_known:
  StrCmp $R7 "" takeover_done
  IfFileExists $R6 takeover_run
  StrCpy $R6 "$R7\uninstall.exe"
  IfFileExists $R6 takeover_run takeover_done

  takeover_run:
  DetailPrint "Removing MemoryCore Castle from $R7 (its memory, keys and settings stay)"
  ; run in place (_?=) so ExecWait waits for it; never /DELETEAPPDATA
  ExecWait '"$R6" /S _?=$R7'
  ; an uninstaller run in place cannot delete itself; the folder goes only when it is empty
  Delete "$R7\uninstall.exe"
  RMDir "$R7"

  takeover_done:
  Pop $R9
  Pop $R8
  Pop $R7
  Pop $R6
!macroend
