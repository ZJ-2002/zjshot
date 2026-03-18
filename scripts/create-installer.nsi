; =============================================================================
; ZjShot Windows 安装程序 (NSIS 脚本)
; =============================================================================
; 使用方法:
;   1. 安装 NSIS: https://nsis.sourceforge.io/Download
;   2. 编译: makensis scripts/create-installer.nsi
;   3. 或使用 HM NIS Edit 图形界面
; =============================================================================

!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "LogicLib.nsh"

; 应用程序信息
!define PRODUCT_NAME "ZjShot"
!define PRODUCT_VERSION "0.1.0"
!define PRODUCT_PUBLISHER "zjshot"
!define PRODUCT_WEB_SITE "https://github.com/zjshot/zjshot"
!define PRODUCT_DIR_REGKEY "Software\Microsoft\Windows\CurrentVersion\App Paths\zjshot.exe"
!define PRODUCT_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"
!define PRODUCT_UNINST_ROOT_KEY "HKLM"

; 压缩设置
SetCompressor lzma

; 现代界面设置
!define MUI_ABORTWARNING
!define MUI_ICON "${NSISDIR}\Contrib\Graphics\Icons\modern-install.ico"
!define MUI_UNICON "${NSISDIR}\Contrib\Graphics\Icons\modern-uninstall.ico"

; 欢迎页面
!define MUI_WELCOMEPAGE_TITLE "Welcome to ${PRODUCT_NAME} ${PRODUCT_VERSION}"
!define MUI_WELCOMEPAGE_TEXT "This wizard will guide you through the installation of ${PRODUCT_NAME}.\n\n${PRODUCT_NAME} is a lightweight, fast screenshot tool for Windows.\n\nClick Next to continue."
!insertmacro MUI_PAGE_WELCOME

; 许可证页面
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"

; 安装目录选择页面
!define MUI_DIRECTORYPAGE_VERIFYONLEAVE
!insertmacro MUI_PAGE_DIRECTORY

; 组件选择页面
!insertmacro MUI_PAGE_COMPONENTS

; 安装页面
!insertmacro MUI_PAGE_INSTFILES

; 完成页面
!define MUI_FINISHPAGE_RUN "$INSTDIR\zjshot.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${PRODUCT_NAME}"
!define MUI_FINISHPAGE_SHOWREADME "$INSTDIR\README.md"
!define MUI_FINISHPAGE_SHOWREADME_TEXT "Show README"
!insertmacro MUI_PAGE_FINISH

; 卸载页面
!insertmacro MUI_UNPAGE_INSTFILES

; 语言选择
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "SimpChinese"

; 安装程序名称
Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "..\releases\zjshot-setup-${PRODUCT_VERSION}.exe"
InstallDir "$PROGRAMFILES64\${PRODUCT_NAME}"
InstallDirRegKey HKLM "${PRODUCT_DIR_REGKEY}" ""
ShowInstDetails show
ShowUnInstDetails show

; 请求管理员权限
RequestExecutionLevel admin

; =============================================================================
; 安装部分
; =============================================================================
Section "Main Program" SEC01
    SectionIn RO
    
    SetOutPath "$INSTDIR"
    SetOverwrite ifnewer
    
    ; 主程序文件
    File "..\target\release\zjshot.exe"
    File "..\README.md"
    File "..\LICENSE"
    
    ; 配置文件
    SetOutPath "$APPDATA\zjshot"
    File /oname=config.toml "..\docs\config.example.toml"
    
    ; 创建卸载程序
    WriteUninstaller "$INSTDIR\uninstall.exe"
    
    ; 创建开始菜单快捷方式
    CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
    CreateShortcut "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk" "$INSTDIR\zjshot.exe"
    CreateShortcut "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall.lnk" "$INSTDIR\uninstall.exe"
    CreateShortcut "$SMPROGRAMS\${PRODUCT_NAME}\README.lnk" "$INSTDIR\README.md"
    
    ; 创建桌面快捷方式
    CreateShortcut "$DESKTOP\${PRODUCT_NAME}.lnk" "$INSTDIR\zjshot.exe"
    
    ; 注册应用程序
    WriteRegStr HKLM "${PRODUCT_DIR_REGKEY}" "" "$INSTDIR\zjshot.exe"
    WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "DisplayName" "${PRODUCT_NAME}"
    WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "UninstallString" "$INSTDIR\uninstall.exe"
    WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "DisplayIcon" "$INSTDIR\zjshot.exe"
    WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
    WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
    WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
    
    ; 计算安装大小
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    IntFmt $0 "0x%08X" $0
    WriteRegDWORD HKLM "${PRODUCT_UNINST_KEY}" "EstimatedSize" "$0"
    
    ; 添加到 PATH 环境变量
    EnVar::AddValue "PATH" "$INSTDIR"
SectionEnd

Section "Desktop Shortcut" SEC02
    CreateShortcut "$DESKTOP\${PRODUCT_NAME}.lnk" "$INSTDIR\zjshot.exe" "" "$INSTDIR\zjshot.exe" 0
SectionEnd

Section "Start Menu Shortcuts" SEC03
    CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
    CreateShortcut "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk" "$INSTDIR\zjshot.exe"
    CreateShortcut "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall.lnk" "$INSTDIR\uninstall.exe"
SectionEnd

Section "Context Menu Integration" SEC04
    ; 添加到右键菜单
    WriteRegStr HKCR "Directory\Background\shell\ZjShot" "" "Capture with ZjShot"
    WriteRegStr HKCR "Directory\Background\shell\ZjShot" "Icon" "$INSTDIR\zjshot.exe"
    WriteRegStr HKCR "Directory\Background\shell\ZjShot\command" "" '"$INSTDIR\zjshot.exe" --save "%V"'
SectionEnd

; =============================================================================
; 卸载部分
; =============================================================================
Section Uninstall
    ; 删除程序文件
    Delete "$INSTDIR\zjshot.exe"
    Delete "$INSTDIR\README.md"
    Delete "$INSTDIR\LICENSE"
    Delete "$INSTDIR\uninstall.exe"
    
    ; 删除快捷方式
    Delete "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk"
    Delete "$SMPROGRAMS\${PRODUCT_NAME}\Uninstall.lnk"
    Delete "$SMPROGRAMS\${PRODUCT_NAME}\README.lnk"
    Delete "$DESKTOP\${PRODUCT_NAME}.lnk"
    
    ; 删除开始菜单目录
    RMDir "$SMPROGRAMS\${PRODUCT_NAME}"
    
    ; 删除安装目录
    RMDir "$INSTDIR"
    
    ; 删除右键菜单
    DeleteRegKey HKCR "Directory\Background\shell\ZjShot"
    
    ; 删除注册表项
    DeleteRegKey HKLM "${PRODUCT_DIR_REGKEY}"
    DeleteRegKey HKLM "${PRODUCT_UNINST_KEY}"
    
    ; 从 PATH 环境变量移除
    EnVar::DeleteValue "PATH" "$INSTDIR"
    
    ; 询问是否删除配置
    MessageBox MB_YESNO|MB_ICONQUESTION "Do you want to delete your configuration files?" /SD IDNO IDNO SkipConfigDelete
        RMDir /r "$APPDATA\zjshot"
    SkipConfigDelete:
    
    SetAutoClose true
SectionEnd

; =============================================================================
; 函数
; =============================================================================
Function .onInit
    ; 检查是否已安装
    ReadRegStr $R0 HKLM "${PRODUCT_UNINST_KEY}" "UninstallString"
    StrCmp $R0 "" done
    
    MessageBox MB_YESNOCANCEL|MB_ICONQUESTION \
        "${PRODUCT_NAME} is already installed. Do you want to uninstall the previous version first?" \
        /SD IDYES IDYES uninstall IDCANCEL cancel
    
    ; 选择 No - 继续安装（覆盖）
    Goto done
    
    uninstall:
        ExecWait '"$R0" /S _?=$INSTDIR'
        Goto done
    
    cancel:
        Abort
    
    done:
FunctionEnd

Function un.onUninstallSuccess
    HideWindow
    MessageBox MB_ICONINFORMATION|MB_OK "${PRODUCT_NAME} has been successfully removed from your computer." /SD IDOK
FunctionEnd

; =============================================================================
; 描述
; =============================================================================
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
    !insertmacro MUI_DESCRIPTION_TEXT ${SEC01} "Main program files (required)"
    !insertmacro MUI_DESCRIPTION_TEXT ${SEC02} "Create a shortcut on the desktop"
    !insertmacro MUI_DESCRIPTION_TEXT ${SEC03} "Create shortcuts in the Start Menu"
    !insertmacro MUI_DESCRIPTION_TEXT ${SEC04} "Add ZjShot to the right-click context menu"
!insertmacro MUI_FUNCTION_DESCRIPTION_END
