# ============================================================================
#  PowerShell 7 Profile  —  由 Claude 配置 (2026-06)
#  结构: 编码 → 模块 → PSReadLine → Prompt引擎 → zoxide → fzf → 别名/函数
#  每个集成都做了存在性检查, 缺工具不会报错.
# ============================================================================

# ---- 编码: 全程 UTF-8, 避免中文/图标乱码 ----------------------------------
$OutputEncoding = [Console]::OutputEncoding = [Console]::InputEncoding = `
    [System.Text.UTF8Encoding]::new()

# ---- 抑制 pwsh 升级横幅 (升级统一走 winget) ----------------------------
$env:POWERSHELL_UPDATECHECK = 'Off'

# ---- 模块 ------------------------------------------------------------------
Import-Module Terminal-Icons -ErrorAction SilentlyContinue   # ls 文件图标

# ============================================================================
#  PSReadLine  —  补全 / 历史 / 语法高亮 的体验核心
# ============================================================================
if (Get-Module -ListAvailable PSReadLine) {
    Import-Module PSReadLine
    Set-PSReadLineOption -EditMode Windows
    Set-PSReadLineOption -HistoryNoDuplicates
    Set-PSReadLineOption -HistorySearchCursorMovesToEnd
    Set-PSReadLineOption -MaximumHistoryCount 10000
    Set-PSReadLineOption -BellStyle None              # 关掉烦人的蜂鸣

    # 预测式补全: 历史 + 插件(模块补全), 列表视图展示候选
    # (输出被重定向的非交互场景不支持, 用 try 静默跳过)
    try {
        Set-PSReadLineOption -PredictionSource HistoryAndPlugin -ErrorAction Stop
        Set-PSReadLineOption -PredictionViewStyle ListView -ErrorAction Stop
    } catch { }

    # Tab = 菜单式补全 (可视化选择, 比循环补全好用)
    Set-PSReadLineKeyHandler -Key Tab        -Function MenuComplete
    # ↑/↓ = 基于已输入前缀搜索历史
    Set-PSReadLineKeyHandler -Key UpArrow    -Function HistorySearchBackward
    Set-PSReadLineKeyHandler -Key DownArrow  -Function HistorySearchForward
    # → = 接受灰色预测建议 (光标在行尾时)
    Set-PSReadLineKeyHandler -Key RightArrow -Function ForwardChar
    Set-PSReadLineKeyHandler -Key Ctrl+f     -Function AcceptSuggestion

    # 语法高亮配色 (Catppuccin 风)
    Set-PSReadLineOption -Colors @{
        Command            = "#89b4fa"
        Parameter          = "#cba6f7"
        Operator           = "#94e2d5"
        Variable           = "#f9e2af"
        String             = "#a6e3a1"
        Number             = "#fab387"
        Type               = "#f5c2e7"
        Comment            = "#6c7086"
        Keyword            = "#f38ba8"
        InlinePrediction   = "#585b70"
        ListPrediction     = "#6c7086"
    }
}

# ============================================================================
#  Prompt 预设  —  3 选 1, 用 Switch-Prompt 切换 (重开终端生效)
#    rainbow    : 默认, oh-my-posh powerlevel10k_rainbow (彩虹 powerline)
#    starship   : 双行 Catppuccin (starship.toml)
#    catppuccin : oh-my-posh Catppuccin powerline (配色与终端统一)
# ============================================================================
$script:PromptEngineFile = "$HOME\.prompt-engine"
$script:PromptPreset = if (Test-Path $script:PromptEngineFile) {
    (Get-Content $script:PromptEngineFile -Raw).Trim()
} else { 'rainbow' }
if ($script:PromptPreset -eq 'omp') { $script:PromptPreset = 'catppuccin' }  # 兼容旧值

# omp 预设 -> 主题文件
$script:OmpThemes = @{
    rainbow    = "$HOME\.poshthemes\powerlevel10k_rainbow.omp.json"
    catppuccin = "$HOME\.config\catppuccin_mocha.omp.json"
}

# Transient prompt: 命令回车后, 历史行的双行提示符塌成极简 ❯ → scrollback 更干净 (与 mac 对称)。
# Enable-TransientPrompt 由 starship init 定义, 故在下方 starship 分支 init 后调用; 只在 starship 预设生效。
function Invoke-Starship-TransientFunction { &starship module character }

if ($script:OmpThemes.ContainsKey($script:PromptPreset) -and (Get-Command oh-my-posh -ErrorAction SilentlyContinue)) {
    $ompTheme = $script:OmpThemes[$script:PromptPreset]
    if (Test-Path $ompTheme) {
        oh-my-posh init pwsh --config $ompTheme | Invoke-Expression
    }
    elseif (Get-Command starship -ErrorAction SilentlyContinue) {   # 缺主题文件 -> 回退 starship
        $env:STARSHIP_CONFIG = "$HOME\.config\starship.toml"
        Invoke-Expression (&starship init powershell)
        if (Get-Command Enable-TransientPrompt -ErrorAction SilentlyContinue) { Enable-TransientPrompt }
    }
}
elseif (Get-Command starship -ErrorAction SilentlyContinue) {
    $env:STARSHIP_CONFIG = "$HOME\.config\starship.toml"
    Invoke-Expression (&starship init powershell)
    if (Get-Command Enable-TransientPrompt -ErrorAction SilentlyContinue) { Enable-TransientPrompt }
}

function Switch-Prompt {
    param([ValidateSet('starship','rainbow','catppuccin')]$Preset = 'rainbow')
    Set-Content $script:PromptEngineFile $Preset -NoNewline
    Write-Host "Prompt 预设已切换为 '$Preset' — 重开终端 (或 Reload-Profile) 生效." -ForegroundColor Green
}

# ============================================================================
#  zoxide  —  智能 cd (记忆访问频率, z 跳到任意常用目录)
# ============================================================================
if (Get-Command zoxide -ErrorAction SilentlyContinue) {
    Invoke-Expression (& { (zoxide init powershell --cmd cd | Out-String) })
    # cd 已被 zoxide 接管: `cd proj` 模糊跳转; `cdi` 交互式选择
}

# ============================================================================
#  PSFzf  —  fzf 模糊查找集成
#    Ctrl+R = 搜历史   Ctrl+T = 搜文件   Alt+C = 搜目录并cd
# ============================================================================
if ((Get-Module -ListAvailable PSFzf) -and (Get-Command fzf -ErrorAction SilentlyContinue)) {
    Import-Module PSFzf
    Set-PsFzfOption -PSReadlineChordProvider 'Ctrl+t' -PSReadlineChordReverseHistory 'Ctrl+r'
    Set-PsFzfOption -TabExpansion             # Tab 用 fzf 补全
    $env:FZF_DEFAULT_OPTS = @'
--height=60% --layout=reverse --border=rounded --margin=1 --padding=1
--prompt='  ' --pointer='▶' --marker='✓'
--color=fg:#cdd6f4,header:#f38ba8,info:#cba6f7,pointer:#f5e0dc
--color=marker:#a6e3a1,fg+:#cdd6f4,prompt:#cba6f7,hl:#f38ba8,hl+:#f38ba8
--color=selected-bg:#45475a,border:#6c7086,label:#cdd6f4
'@ -replace "`r`n", ' '
    if (Get-Command fd -ErrorAction SilentlyContinue) {
        $env:FZF_DEFAULT_COMMAND = 'fd --hidden --strip-cwd-prefix --exclude .git'
        $env:FZF_CTRL_T_COMMAND  = $env:FZF_DEFAULT_COMMAND
        $env:FZF_ALT_C_COMMAND   = 'fd --type directory --hidden --strip-cwd-prefix --exclude .git'
    }
}

# ============================================================================
#  现代 CLI 工具别名
# ============================================================================
# --- eza: 替代 ls (带图标/git状态/树形) ---
if (Get-Command eza -ErrorAction SilentlyContinue) {
    $eza = '--icons --group-directories-first --color=always'
    function ls  { eza @($eza.Split()) @args }
    function ll  { eza -l --git --time-style=long-iso @($eza.Split()) @args }
    function la  { eza -la --git --time-style=long-iso @($eza.Split()) @args }
    function lt  { eza --tree --level=2 @($eza.Split()) @args }
    function ltt { eza --tree --level=3 @($eza.Split()) @args }
}

# --- bat: 替代 cat (语法高亮/行号) ---
if (Get-Command bat -ErrorAction SilentlyContinue) {
    $env:BAT_THEME = 'Catppuccin Mocha'
    function cat  { bat --style=numbers,changes @args }
    function catp { bat --style=plain @args }        # 纯净版(无行号, 适合复制)
    # 用 bat 给 --help 上色
    function bathelp { & $args[0] --help 2>&1 | bat --plain --language=help }
}

# --- ripgrep / fd 友好别名 ---
if (Get-Command rg -ErrorAction SilentlyContinue) { Set-Alias grep rg }
if (Get-Command fd -ErrorAction SilentlyContinue) { Set-Alias find fd }

# --- fastfetch: 系统信息展示 (Catppuccin Mocha 主题, 配置在 ~/.config/fastfetch) ---
if (Get-Command fastfetch -ErrorAction SilentlyContinue) {
    function ff       { fastfetch @args }                                   # 完整展示
    function neofetch { fastfetch @args }                                   # 习惯别名
    function ffmini   { fastfetch --logo none -s title:os:kernel:uptime:cpu:gpu:memory @args }  # 精简无 logo
}

# ============================================================================
#  常用 QoL 函数
# ============================================================================
function which { (Get-Command @args -ErrorAction SilentlyContinue).Source }   # 查命令路径
function mkcd  { param($p) New-Item -ItemType Directory -Force $p | Out-Null; Set-Location $p }  # 建目录并进入
function touch { param($p) if (Test-Path $p) { (Get-Item $p).LastWriteTime = Get-Date } else { New-Item -ItemType File $p | Out-Null } }
function ..    { Set-Location .. }
function ...   { Set-Location ../.. }
function ....  { Set-Location ../../.. }
function ~     { Set-Location $HOME }
function Edit-Profile   { code $PROFILE }        # 改 profile
function Reload-Profile { . $PROFILE; Write-Host "Profile 已重载." -ForegroundColor Green }
function gs  { git status @args }
function gd  { git diff @args }
function gl  { git log --oneline --graph --decorate -20 @args }
function gco { git checkout @args }

# 把本机配置同步回 winterm-setting 仓库 (采集 + 提交 + 推送)
# 仓库路径由 install.ps1 写入 ~/.winterm-repo —— profile 已被 copy 到 $PROFILE,
# 无法用 $PSScriptRoot 反推仓库, 故靠这个每机 pointer 文件定位 sync.ps1.
function Sync-WinTerm {
    param([string]$Message = 'sync: 本机配置更新', [switch]$NoPush)
    $repoFile = "$HOME\.winterm-repo"
    if (-not (Test-Path $repoFile)) {
        Write-Host "找不到 $repoFile —— 在仓库目录重跑 install.ps1 (会写入仓库路径)。" -ForegroundColor Yellow
        return
    }
    $sync = Join-Path (Get-Content $repoFile -Raw).Trim() 'sync.ps1'
    if (-not (Test-Path $sync)) {
        Write-Host "仓库路径已失效 (sync.ps1 不存在): $sync —— 重跑 install.ps1 更新。" -ForegroundColor Yellow
        return
    }
    & $sync -Message $Message -NoPush:$NoPush
}

# ============================================================================
#  欢迎信息 (可删)
#  关键: 仅在真正的交互终端打印; 输出被重定向/捕获时保持静默,
#  否则会污染任何 spawn pwsh 并解析 stdout 的工具(如 Claude Code 贴图).
# ============================================================================
if (-not [Console]::IsOutputRedirected) {
    # fastfetch 系统信息卡 (不想每次开终端显示就删掉这两行)
    if (Get-Command fastfetch -ErrorAction SilentlyContinue) { fastfetch }
    Write-Host "  PowerShell $($PSVersionTable.PSVersion)  ·  Prompt: $script:PromptPreset  ·  输入 " `
        -NoNewline -ForegroundColor DarkGray
    Write-Host "Get-Help-Setup" -NoNewline -ForegroundColor Cyan
    Write-Host " 看快捷键" -ForegroundColor DarkGray
}

function Get-Help-Setup {
@"

  快捷键 & 命令速查
  ─────────────────────────────────────────────
  Ctrl+R    fzf 模糊搜命令历史
  Ctrl+T    fzf 模糊搜文件 (插入路径)
  Alt+C     fzf 模糊搜目录并 cd 进入
  Tab       菜单式补全 (再次 Tab 切换候选)
  ↑ / ↓     按已输入前缀搜历史
  Ctrl+F    接受灰色预测建议

  cd <部分名>   zoxide 智能跳转常用目录
  cdi           交互式选目录
  ll / la / lt  eza 列表 / 含隐藏 / 树形
  cat <file>    bat 语法高亮查看
  z- grep/find  = ripgrep / fd
  mkcd <dir>    建目录并进入
  ff / ffmini   fastfetch 系统信息卡 (完整 / 精简)
  Switch-Prompt starship|rainbow|catppuccin   切换提示符预设
  Reload-Profile               重载本配置
  ─────────────────────────────────────────────
"@ | Write-Host -ForegroundColor Gray
}
