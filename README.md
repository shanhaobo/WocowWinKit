# WocowWinKit

Windows 个人习惯与开发环境一键配置工具（**Tauri v2 + Rust + React + TypeScript + Tailwind CSS**，超轻量单文件便携 `.exe`，Win11 开箱即用）。

## 核心功能

0. **中 / 英 / 日三语界面 (UI i18n) 与模块化一键全自动装机**
   - 软件界面原生支持 **简体中文 / English / 日本語** 实时切换（在尚未安装中文字体的纯英文/日文 Windows 新机上首次打开自动适配英文/日文界面，彻底告别方框乱码）。
   - 首页“一键全自动配置新机”卡片内直接支持按需勾选/跳过全部 **6 大模块**（**用户目录重定向 → 系统语言与区域 → 通用软件 → 终端美化方案 → 开发软件 → AI 软件**），勾选状态自动持久化至 `wocow-config.json`，并严格按依赖顺序自动编排。

1. **用户目录重定向（Windows Known Folders）**
   - 支持全部 12 个 Windows 标准用户目录（桌面、文档、下载、图片、音乐、视频、收藏夹、链接、保存的游戏、联系人、搜索、3D 对象），统一映射到指定父目录（默认 `D:\__Sys_ShellFolders__`）。
   - 安全迁移：自动生成快照备份 → 安全复制旧文件（不覆盖目标已有文件、保留 `desktop.ini`）→ 原生 Win32 `SHSetKnownFolderPath` 切换指向 → 默认保留原文件（可选勾选迁移后清理）。
   - 自动检测并跳过 OneDrive 托管目录，支持**一键还原到上次快照或 Windows 默认路径**。

2. **系统语言与区域（简体中文 / 英语 / 日语多国语言包与输入法管理）**
   - 支持为 Windows 系统按需勾选下载安装 **简体中文 (`zh-CN`)**、**英语 (`en-US`)** 与 **日语 (`ja-JP`)** 官方语言包、字体及词库，并管理 **美式英语键盘 / 微软拼音 / Microsoft 日语 IME**（支持保持 `en-US` 排第一防终端误触，`Win + Space` 切换中/英/日）。
   - 支持按需设置非 Unicode 防乱码系统区域（`zh-CN` CP936 / `ja-JP` CP932 / `en-US` CP1252）、Windows 界面显示语言（自动识别 *Home Single Language 单语言版* 限制）与中国 (`UTC+8`) / 日本 (`UTC+9`) / 美国区域格式及系统时区；绝不自动强制重启。

3. **三类软件分页管理（通用软件 / 开发软件 / AI 软件）**
   - **通用软件**：内置 PowerShell 7 最新稳定版（GitHub Releases MSI 优先 + winget 备选，严格保留系统 5.1）、Windows Terminal 及终端美化依赖的全部现代 CLI 工具（`zoxide`、`fzf`、`rg`、`fd`、`bat`、`eza`、`delta`、`starship`、`oh-my-posh`、`fastfetch`）。
   - **开发软件**：内置 Git、GitHub CLI (`gh`)、Node.js LTS、**Rustup (Rust 工具链)**、**VS 2022 C++ Build Tools (MSVC，自动附加 VCTools 工作负载)**、**Microsoft Edge WebView2 Runtime**、**.NET 10 SDK** 与 **Python 3.13 + 常用科学计算与图像库**（自动加入 PATH 并通过 `pip` 预装 `numpy`、`pillow`、`pandas`、`scipy`、`matplotlib`、`requests`、`tqdm`、`pyyaml`、`openpyxl`，支持逐项缺库检测与一键补装），支持一键勾选 **Tauri v2 套件**。
   - **AI 软件**：集中管理 **Antigravity CLI (`agy`)**、**OpenAI Codex CLI (`codex`)** 与 **Claude Code (`claude`)** 的官方 PowerShell 安装命令（含 `npm` 备选），支持一键复制、状态检测、内置 PowerShell 代理透传执行或独立终端运行。
   - **普通权限启动 + 按需提权**：主程序以普通用户身份运行，避免新版 `winget` 报 `0x8A15007D`；仅在安装 MSI 与机器级 HKLM 字体时自动拉起 UAC。支持在页面或 `wocow-config.json` 中自由增删 `winget`（含 `--override`）或直链安装包。

4. **终端美化方案全量内置（免外部仓库克隆，单 `.exe` 开箱即用）**
   - 原 `wocowterm-settings` 的全部配置文件（`Microsoft.PowerShell_profile.ps1`、`starship.toml`、`powerlevel10k_rainbow.omp.json`、`catppuccin_mocha.omp.json`、`fastfetch.jsonc`、`Catppuccin Mocha.tmTheme`、`gitconfig-delta`、`windows-terminal-defaults.jsonc`）已直接收归工程 `src-tauri/assets/wocowterm/` 并编译内嵌至单文件 `.exe`，无需运行时 `git clone`。
   - **机器级 HKLM 字体安装**：直接从 Nerd Fonts Release 下载 `JetBrainsMono` 并注册到 `C:\Windows\Fonts` + `HKLM`，彻底避开 `winget-font` 卡死及打包版 Windows Terminal 枚举不到 HKCU 字体的问题。
   - 使用 `pwsh.exe` 动态解析重定向后的 `$PROFILE`、安装 `Terminal-Icons` / `PSFzf`、直接写出内置的 `starship` / `oh-my-posh` / `fastfetch` / `bat` 主题与 `~/.config/gitconfig-delta` 分页器配置。
   - 以 **UTF-8 无 BOM** 合并备份 Windows Terminal `settings.json`（Catppuccin Mocha 配色 + `JetBrainsMono NF`），并将 **PowerShell 7 设为默认配置**。

5. **环境体检、网络诊断与绿色便携配置**
   - 启动自动体检（UAC、PS7/PS5.1、目录状态、字体 HKLM、GitHub DNS 劫持检测）。
   - `.exe` 同级目录自动读写 `wocow-config.json`（完全兼容 v1 配置并自动迁移），支持导入/导出，修改前自动写入 `backups/` 快照。

## 开发与打包

```powershell
# 安装前端依赖
npm install

# 前端类型检查与构建
npm run build

# 运行 Rust 后端单元测试
cargo test --manifest-path src-tauri/Cargo.toml

# 打包为单文件便携 .exe（win-x64，前端已内嵌，复用系统 WebView2）
npm run tauri build -- --no-bundle
```

生成的单文件可执行程序位于 `publish/WocowWinKit-v2.6.1.exe`。

### 自动构建与发布（GitHub Actions）

- 已配置 [.github/workflows/release.yml](.github/workflows/release.yml)，推送 `v*` 标签（如 `git tag -a v2.6.1 -m "..." && git push origin v2.6.1`）或在 Actions 页面手动触发 `workflow_dispatch` 时，GitHub Actions 会在 `windows-latest` 上自动完成前端构建、Rust 单元测试、单文件打包、生成 `SHA256SUMS.txt` 并自动发布 GitHub Release，无需本地手工上传 `.exe`。

### 版本号规范

- 格式：`v<Major>.<Minor>.<Build>`（当前：`v2.6.1`）。
- 每添加一个新功能，自动递增中间的小版本号（`Minor`），且最后一位编译版本号从 `1` 开始（如 `v2.6.1` → 下一个新功能 `v2.7.1`）。
- 同一功能内修复或重新编译时，递增最后一位编译版本号（如 `v2.6.1` → `v2.6.2`）。
- v1.x WPF 版本已保留在 Git 历史与 `v1.3.1` 标签中。
