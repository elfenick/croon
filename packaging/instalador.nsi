; Instalador por usuario de Croon. Lo compila scripts/empaquetar.ps1.
Unicode true
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"
!include "Sections.nsh"

!define DATOS "$LOCALAPPDATA\Croon"
; La app se llamaba Cauce. Croon mueve sus datos al abrirse; aquí se quita el programa anterior.
!define DATOS_ANTES "$LOCALAPPDATA\Cauce"
!define REGISTRO_ANTES "Software\Microsoft\Windows\CurrentVersion\Uninstall\Cauce"
!define REGISTRO "Software\Microsoft\Windows\CurrentVersion\Uninstall\Croon"

Name "Croon"
OutFile "${SALIDA}"
InstallDir "$LOCALAPPDATA\Programs\Croon"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ManifestDPIAware true
BrandingText "Croon ${VERSION}"

VIProductVersion "${VERSION}.0"
VIAddVersionKey /LANG=0 "ProductName" "Croon"
VIAddVersionKey /LANG=0 "FileDescription" "Instalador de Croon"
VIAddVersionKey /LANG=0 "FileVersion" "${VERSION}"
VIAddVersionKey /LANG=0 "LegalCopyright" "Proyecto no oficial"

!define MUI_ICON "${RAIZ}\crates\croon-app\croon.ico"
!define MUI_UNICON "${RAIZ}\crates\croon-app\croon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\croon.exe"
!define MUI_FINISHPAGE_RUN_TEXT "$(Abrir)"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
; El primero es el de los sistemas en cualquier otro idioma.
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SpanishInternational"
LangString Abrir ${LANG_ENGLISH} "Open Croon"
LangString Abrir ${LANG_SPANISHINTERNATIONAL} "Abrir Croon"
LangString CroonAbierto ${LANG_ENGLISH} "Croon is open. Close it and select Retry.$\n$\nIf you can't see its window, right-click its icon next to the clock and select Quit."
LangString CroonAbierto ${LANG_SPANISHINTERNATIONAL} "Croon está abierto. Ciérralo y presiona Reintentar.$\n$\nSi no ves su ventana, haz clic derecho en su icono junto al reloj y elige Salir."
LangString EnUso ${LANG_ENGLISH} "croon.exe is in use and can't be replaced. Wait a moment and select Retry."
LangString EnUso ${LANG_SPANISHINTERNATIONAL} "No se puede cambiar croon.exe porque está en uso. Espera un momento y presiona Reintentar."
LangString CauceAbierta ${LANG_ENGLISH} "Cauce, the previous version, is open. Close it and select Retry."
LangString CauceAbierta ${LANG_SPANISHINTERNATIONAL} "Cauce, la versión anterior, está abierta. Ciérrala y presiona Reintentar."
LangString DatosEnUso ${LANG_ENGLISH} "Some of your data is still in use and wasn't deleted.$\n$\nSelect Retry, or Cancel to leave it in:$\n$3"
LangString DatosEnUso ${LANG_SPANISHINTERNATIONAL} "Algunos datos siguen en uso y no se han borrado.$\n$\nPresiona Reintentar, o Cancelar para dejarlos en:$\n$3"
LangString DatosMal ${LANG_ENGLISH} "Your data wasn't deleted: the folder isn't the expected one.$\n$\nCheck it yourself in:$\n$3"
LangString DatosMal ${LANG_SPANISHINTERNATIONAL} "No se han borrado los datos: la carpeta no es la que se esperaba.$\n$\nCompruébala tú en:$\n$3"
LangString BorrarDatos ${LANG_ENGLISH} "Also delete your Croon data (sign-in, history and settings)?$\n$\nThis can't be undone. If you plan to install Croon again, choose No."
LangString BorrarDatos ${LANG_SPANISHINTERNATIONAL} "¿Borrar también tus datos de Croon (sesión, historial y ajustes)?$\n$\nNo se pueden recuperar. Si piensas volver a instalar Croon, elige No."
LangString SeccionCroon ${LANG_ENGLISH} "Croon (required)"
LangString SeccionCroon ${LANG_SPANISHINTERNATIONAL} "Croon (necesario)"
LangString SeccionEscritorio ${LANG_ENGLISH} "Desktop shortcut"
LangString SeccionEscritorio ${LANG_SPANISHINTERNATIONAL} "Acceso directo en el escritorio"

; Lo pone Croon al actualizarse: se le espera un poco, y al terminar se vuelve a abrir.
Var Actualiza

; Con Croon abierto no se pueden cambiar sus archivos.
!macro ESPERAR_CIERRE un
Function ${un}EsperarCierre
  StrCpy $1 0
  ${Do}
    FindWindow $0 "CroonVentanaPrincipal"
    ${If} $0 == 0
      ${ExitDo}
    ${EndIf}
    ${If} $Actualiza == 1
    ${AndIf} $1 < 60
      IntOp $1 $1 + 1
      Sleep 250
      ${Continue}
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CroonAbierto)" /SD IDCANCEL IDRETRY +3
    SetErrorLevel 2
    Quit
  ${Loop}
FunctionEnd
!macroend
!insertmacro ESPERAR_CIERRE ""
!insertmacro ESPERAR_CIERRE "un."

; La ventana desaparece un poco antes que el proceso: el ejecutable se libera en unos segundos.
!macro ESPERAR_ARCHIVO un
Function ${un}EsperarArchivo
  StrCpy $1 0
  ${DoWhile} ${FileExists} "$INSTDIR\croon.exe"
    ClearErrors
    Delete "$INSTDIR\croon.exe"
    ${IfNot} ${Errors}
      ${ExitDo}
    ${EndIf}
    IntOp $1 $1 + 1
    ${If} $1 > 20
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(EnUso)" /SD IDCANCEL IDRETRY +3
      SetErrorLevel 2
      Quit
      StrCpy $1 0
    ${EndIf}
    Sleep 500
  ${Loop}
FunctionEnd
!macroend
!insertmacro ESPERAR_ARCHIVO ""
!insertmacro ESPERAR_ARCHIVO "un."

Function EsperarCierreAnterior
  ${Do}
    FindWindow $0 "CauceVentanaPrincipal"
    ${If} $0 == 0
      ${ExitDo}
    ${EndIf}
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CauceAbierta)" /SD IDCANCEL IDRETRY +3
    SetErrorLevel 2
    Quit
  ${Loop}
FunctionEnd

; Quita Cauce, el nombre anterior de la app, y solo los archivos que instalaba. No toca los datos.
Function QuitarAnterior
  ReadRegStr $2 HKCU "${REGISTRO_ANTES}" "InstallLocation"
  ${If} $2 == ""
    StrCpy $2 "$LOCALAPPDATA\Programs\Cauce"
  ${EndIf}
  StrCpy $1 0
  ${DoWhile} ${FileExists} "$2\cauce.exe"
    ClearErrors
    Delete "$2\cauce.exe"
    ${IfNot} ${Errors}
      ${ExitDo}
    ${EndIf}
    IntOp $1 $1 + 1
    ${If} $1 > 20
      ; Sigue en uso: se deja entero, con su desinstalador, y Croon funciona igual.
      Return
    ${EndIf}
    Sleep 500
  ${Loop}
  Delete "$2\AVISOS-DE-TERCEROS.txt"
  Delete "$2\LEEME.md"
  Delete "$2\desinstalar.exe"
  RMDir "$2"
  Delete "$SMPROGRAMS\Cauce.lnk"
  Delete "$DESKTOP\Cauce.lnk"
  DeleteRegKey HKCU "${REGISTRO_ANTES}"
FunctionEnd

; Borra la carpeta de datos que diga $3, y solo esa. WebView2 puede tardar en soltar sus archivos.
Function un.BorrarDatos
  ${If} $LOCALAPPDATA == ""
  ${OrIfNot} ${FileExists} "$LOCALAPPDATA\*.*"
    Goto mal
  ${EndIf}
  ; Si la carpeta es un enlace a otro sitio no se sigue.
  System::Call 'kernel32::GetFileAttributesW(w "$3") i .r1'
  ${If} $1 = -1
    Goto mal
  ${EndIf}
  IntOp $1 $1 & 0x400
  ${If} $1 <> 0
    Goto mal
  ${EndIf}
  ; Tiene que parecer la de Croon.
  ${IfNot} ${FileExists} "$3\registro.log"
  ${AndIfNot} ${FileExists} "$3\croon.db"
  ${AndIfNot} ${FileExists} "$3\cauce.db"
  ${AndIfNot} ${FileExists} "$3\ajustes.json"
    Goto mal
  ${EndIf}
  otra:
  StrCpy $1 0
  ${Do}
    RMDir /r "$3"
    ${IfNot} ${FileExists} "$3\*.*"
      Return
    ${EndIf}
    IntOp $1 $1 + 1
    Sleep 500
  ${LoopUntil} $1 >= 20
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(DatosEnUso)" /SD IDCANCEL IDRETRY otra
  Return
  mal:
  MessageBox MB_OK|MB_ICONEXCLAMATION "$(DatosMal)" /SD IDOK
FunctionEnd

Section "$(SeccionCroon)" SEC_CROON
  SectionIn RO
  Call EsperarCierre
  Call EsperarCierreAnterior
  SetOutPath "$INSTDIR"
  Call EsperarArchivo
  File "${RAIZ}\target\release\croon.exe"
  File "${RAIZ}\target\AVISOS-DE-TERCEROS.txt"
  File "${RAIZ}\LEEME.md"
  WriteUninstaller "$INSTDIR\desinstalar.exe"
  CreateShortCut "$SMPROGRAMS\Croon.lnk" "$INSTDIR\croon.exe"
  ; Con esto Windows enseña «Croon» en los controles multimedia. Si falla, todo lo demás funciona.
  ExecWait '"$INSTDIR\croon.exe" --acceso "$SMPROGRAMS\Croon.lnk"'
  WriteRegStr HKCU "${REGISTRO}" "DisplayName" "Croon"
  WriteRegStr HKCU "${REGISTRO}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${REGISTRO}" "DisplayIcon" "$INSTDIR\croon.exe"
  WriteRegStr HKCU "${REGISTRO}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${REGISTRO}" "UninstallString" '"$INSTDIR\desinstalar.exe"'
  WriteRegStr HKCU "${REGISTRO}" "QuietUninstallString" '"$INSTDIR\desinstalar.exe" /S'
  WriteRegDWORD HKCU "${REGISTRO}" "NoModify" 1
  WriteRegDWORD HKCU "${REGISTRO}" "NoRepair" 1
  SectionGetSize ${SEC_CROON} $0
  WriteRegDWORD HKCU "${REGISTRO}" "EstimatedSize" $0
  Call QuitarAnterior
SectionEnd

Section "$(SeccionEscritorio)" SEC_ESCRITORIO
  CreateShortCut "$DESKTOP\Croon.lnk" "$INSTDIR\croon.exe"
  ExecWait '"$INSTDIR\croon.exe" --acceso "$DESKTOP\Croon.lnk"'
SectionEnd

Function .onInit
  ${GetParameters} $0
  ClearErrors
  ${GetOptions} $0 "/ACTUALIZAR" $1
  ${IfNot} ${Errors}
    StrCpy $Actualiza 1
    ; Quien quitó el acceso directo del escritorio no lo quiere de vuelta con cada versión.
    ${IfNot} ${FileExists} "$DESKTOP\Croon.lnk"
      !insertmacro UnselectSection ${SEC_ESCRITORIO}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function .onInstSuccess
  ${If} $Actualiza == 1
    Exec '"$INSTDIR\croon.exe"'
  ${EndIf}
FunctionEnd

Section "Uninstall"
  Call un.EsperarCierre
  Call un.EsperarArchivo
  Delete "$INSTDIR\AVISOS-DE-TERCEROS.txt"
  Delete "$INSTDIR\LEEME.md"
  Delete "$INSTDIR\desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Croon.lnk"
  Delete "$DESKTOP\Croon.lnk"
  DeleteRegKey HKCU "${REGISTRO}"
  ; Los datos se conservan salvo que se pida lo contrario; en modo silencioso, siempre.
  ; Los de Cauce siguen ahí si Croon no llegó a abrirse.
  ${If} ${FileExists} "${DATOS}\*.*"
  ${OrIf} ${FileExists} "${DATOS_ANTES}\*.*"
    MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$(BorrarDatos)" /SD IDNO IDNO conservar
    ${If} ${FileExists} "${DATOS}\*.*"
      StrCpy $3 "${DATOS}"
      Call un.BorrarDatos
    ${EndIf}
    ; Si Cauce sigue instalado, esos datos son suyos.
    ReadRegStr $2 HKCU "${REGISTRO_ANTES}" "InstallLocation"
    ${If} $2 == ""
    ${AndIf} ${FileExists} "${DATOS_ANTES}\*.*"
      StrCpy $3 "${DATOS_ANTES}"
      Call un.BorrarDatos
    ${EndIf}
    conservar:
  ${EndIf}
SectionEnd
