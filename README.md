# WocowWinDevSettings

Windows 个人习惯与开发环境一键配置工具（C# / .NET 10 WPF + WPF-UI Fluent 风格，可打包为单文件自包含 `.exe`）。

## 核心功能

1. **用户目录重定向（Windows Known Folders）**
   - 支持全部 12 个 Windows 标准用户目录（桌面、文档、下载、图片、音乐、视频、收藏夹、链接、保存的游戏、联系人、搜索、3D 对象），统一映射到指定父目录（默认 `D:\__Sys_ShellFolders__`）。
   - 安全迁移：自动生成快照备份 → 安全复制旧文件（不覆盖目标已有文件、保留 `desktop.ini`）→ Win32 `SHSetKnownFolderPath` 切换指向 → 默认保留原文件（可选勾选迁移后清理）。
   - 自动检测并跳过 OneDrive 托管目录，支持**一键还原到上次快照或 Windows 默认路径**。

2. **可配置软件清单与 PowerShell 7 最新稳定版**
   - 内置 PowerShell 7 最新稳定版、Windows Terminal、Git、GitHub CLI (`gh`) 及 `wocowterm-settings` 依赖的全部现代 CLI 工具（`zoxide`、`fzf`、`rg`、`fd`、`bat`、`eza`、`delta`、`starship`、`oh-my-posh`、`fastfetch`、`Node.js LTS`）。
   - **PowerShell 7 最新稳定版**：优先从 GitHub Releases 下载最新稳定版 `.msi` 静默安装/升级（支持 HTTP/SOCKS 代理和自定义 GitHub 镜像前缀，按需触发 UAC），`winget` 备选，严格保留系统自带 PowerShell 5.1 在 PATH 中不动。
   - **普通权限启动 + 按需提权**：主程序以普通用户身份运行，避免新版 `winget` 报 `0x8A15007D` 拦截便携包安装；仅在安装 MSI 与机器级 HKLM 字体时自动拉起 UAC。
   - 支持在软件界面或便携 `wocow-config.json` 中自由增删 `winget` / 直链安装包软件。

3. **终端美化方案深度集成（[wocowterm-settings](https://cnb.cool/shanhaobo/wocowterm-settings)）**
   - 动态 `clone/pull` 仓库至 `.exe` 同级目录 `wocowterm-settings`（支持自定义路径，兼容 `~/.winterm-repo` 与 `Sync-WinTerm`）。
   - **机器级 HKLM 字体安装**：直接从 Nerd Fonts Release 下载 `JetBrainsMono` 并注册到 `C:\Windows\Fonts` + `HKLM`，彻底避开 `winget-font` 卡死及打包版 Windows Terminal 枚举不到 HKCU 字体的问题。
   - 使用 `pwsh.exe` 动态解析重定向后的 `$PROFILE`、安装 `Terminal-Icons` / `PSFzf`、部署 `starship` / `oh-my-posh` / `fastfetch` / `bat` 主题与 `git delta` 配置。
   - 以 **UTF-8 无 BOM** 合并备份 Windows Terminal `settings.json`（Catppuccin Mocha 配色 + `JetBrainsMono NF`），并将 **PowerShell 7 设为默认配置**。

4. **AI 编程 CLI 专页（Antigravity / Codex / Claude Code）**
   - 专门集中管理 **Antigravity CLI (`agy`)**、**OpenAI Codex CLI (`codex`)** 与 **Claude Code (`claude`)** 的官方 PowerShell 安装命令（含 `npm` 备选切换）。
   - 支持实时检测本机安装状态与版本、一键复制单条或全部命令、内置 PowerShell 后台执行（自动透传代理）或弹出独立 PowerShell 终端窗口运行。

5. **环境体检、网络诊断与绿色便携配置**
   - 启动自动体检（UAC、PS7/PS5.1、目录状态、字体 HKLM、GitHub DNS 劫持检测）。
   - `.exe` 同级目录自动读写 `wocow-config.json`，支持导入/导出，修改前自动写入 `backups/` 快照。

## 开发与打包

```powershell
# 运行单元测试
dotnet test

# 开发运行
dotnet run --project src/WocowWinDevSettings/WocowWinDevSettings.csproj

# 打包为单文件自包含便携 .exe（win-x64，新装 Windows 零运行时依赖直接运行）
dotnet publish src/WocowWinDevSettings/WocowWinDevSettings.csproj -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -o publish
```

生成的单文件可执行程序位于 `publish/WocowWinDevSettings-v1.3.1.exe`。

### 版本号规范

- 格式：`v<Major>.<Minor>.<Build>`（当前：`v1.3.1`）。
- 每添加一个新功能，自动递增中间的小版本号（`Minor`），且最后一位编译版本号从 `1` 开始（如 `v1.2.1` → 下一个新功能 `v1.3.1`）。
- 同一功能内修复或重新编译时，递增最后一位编译版本号（如 `v1.2.1` → `v1.2.2`）。
- 输出文件名、窗口标题与 `User-Agent` 均自动跟随 `WocowWinDevSettings.csproj` 中的 `<Version>`。
