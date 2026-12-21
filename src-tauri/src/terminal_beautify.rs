use crate::ai_cli::encode_powershell_command;
use crate::config_service::ConfigService;
use crate::log_service::LogService;
use crate::models::{NetworkSettingsConfig, TerminalSettingsConfig, TerminalStepId, TerminalStepResult};
use crate::network;
use crate::process_runner::{
    expand_env_vars, find_executable, refresh_process_path, run_elevated, run_process,
};
use crate::win32_native;
use chrono::Local;
use serde_json::{json, Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const POWERSHELL_CORE_PROFILE_GUID: &str = "{574e775e-4f2a-5b96-ac1e-a2962a402336}";
pub const POWERSHELL_CORE_SOURCE: &str = "Windows.Terminal.PowershellCore";

pub fn resolve_local_repo_path(terminal: &TerminalSettingsConfig, base_dir: &Path) -> PathBuf {
    let raw = if terminal.local_repo_path.trim().is_empty() {
        "wocowterm-settings"
    } else {
        terminal.local_repo_path.trim()
    };
    let expanded = expand_env_vars(raw).trim().to_string();
    let p = PathBuf::from(&expanded);
    if p.is_absolute() {
        p
    } else {
        base_dir.join(p)
    }
}

pub fn find_windows_terminal_settings_path() -> Option<PathBuf> {
    let local_app = std::env::var("LOCALAPPDATA").ok()?;
    let base = Path::new(&local_app);
    let candidates = [
        base.join("Packages")
            .join("Microsoft.WindowsTerminal_8wekyb3d8bbwe")
            .join("LocalState")
            .join("settings.json"),
        base.join("Packages")
            .join("Microsoft.WindowsTerminalPreview_8wekyb3d8bbwe")
            .join("LocalState")
            .join("settings.json"),
        base.join("Microsoft")
            .join("Windows Terminal")
            .join("settings.json"),
    ];

    for c in &candidates {
        if c.is_file() {
            return Some(c.clone());
        }
    }

    let stable_dir = base
        .join("Packages")
        .join("Microsoft.WindowsTerminal_8wekyb3d8bbwe")
        .join("LocalState");
    if stable_dir.is_dir() {
        return Some(stable_dir.join("settings.json"));
    }

    None
}

pub fn read_current_prompt_preset() -> String {
    let Ok(home) = std::env::var("USERPROFILE") else {
        return "未设置".to_string();
    };
    let path = Path::new(&home).join(".prompt-engine");
    if !path.is_file() {
        return "未设置".to_string();
    }
    match fs::read_to_string(path) {
        Ok(s) => s.trim_start_matches('\u{feff}').trim().to_string(),
        Err(_) => "读取失败".to_string(),
    }
}

pub async fn execute_step(
    step_id: TerminalStepId,
    terminal: &TerminalSettingsConfig,
    network_cfg: &NetworkSettingsConfig,
    config_service: &ConfigService,
    log: &LogService,
) -> TerminalStepResult {
    let title = match step_id {
        TerminalStepId::SyncRepo => "1. 同步 wocowterm-settings 仓库",
        TerminalStepId::InstallNerdFontHklm => "2. 安装机器级 Nerd Font (HKLM)",
        TerminalStepId::InstallPowerShellModules => "3. 安装 PowerShell 7 模块",
        TerminalStepId::DeployConfigFiles => "4. 部署终端配置文件与主题",
        TerminalStepId::ConfigureGitDelta => "5. 配置 Git Delta 分页器",
        TerminalStepId::ConfigureWindowsTerminal => "6. 合并 Windows Terminal 设置",
    };

    log.emit_status(format!("终端美化: {title}"));
    let outcome = match step_id {
        TerminalStepId::SyncRepo => sync_repo(terminal, config_service, log).await,
        TerminalStepId::InstallNerdFontHklm => {
            install_nerd_font_hklm(terminal, network_cfg, log).await
        }
        TerminalStepId::InstallPowerShellModules => install_powershell_modules(log).await,
        TerminalStepId::DeployConfigFiles => {
            deploy_config_files(terminal, config_service, log).await
        }
        TerminalStepId::ConfigureGitDelta => {
            configure_git_delta(terminal, config_service, log).await
        }
        TerminalStepId::ConfigureWindowsTerminal => {
            configure_windows_terminal(terminal, config_service, log).await
        }
    };

    match outcome {
        Ok(msg) => {
            log.success("Terminal", format!("{title} -> {msg}"));
            TerminalStepResult {
                id: step_id,
                success: true,
                message: msg,
            }
        }
        Err(err) => {
            log.error("Terminal", format!("{title} 失败: {err}"));
            TerminalStepResult {
                id: step_id,
                success: false,
                message: err,
            }
        }
    }
}

async fn sync_repo(
    terminal: &TerminalSettingsConfig,
    config_service: &ConfigService,
    log: &LogService,
) -> Result<String, String> {
    refresh_process_path();
    let git = find_executable("git")
        .ok_or_else(|| "未检测到 git.exe，请先安装 Git for Windows。".to_string())?;

    let local_path = resolve_local_repo_path(terminal, config_service.base_dir());
    let local_str = local_path.to_string_lossy().to_string();

    if local_path.join(".git").is_dir() {
        log.info("Terminal", format!("仓库已存在，执行 git pull 更新: {local_str}"));
        let res = run_process(
            &git,
            &["-C", &local_str, "pull", "--ff-only"],
            None,
            Some((log, "git")),
            None,
        )
        .await?;
        if !res.success() {
            log.warn(
                "Terminal",
                format!(
                    "git pull 未能快进更新（可能存在本地改动），继续使用当前本地仓库: {}",
                    res.stderr
                ),
            );
        }
    } else {
        if let Some(parent) = local_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if local_path.is_dir()
            && fs::read_dir(&local_path)
                .map(|mut it| it.next().is_some())
                .unwrap_or(false)
        {
            return Err(format!("目标仓库目录非空且不是 git 仓库: {local_str}"));
        }
        log.info(
            "Terminal",
            format!("正在克隆 {} -> {local_str}", terminal.repo_url),
        );
        let res = run_process(
            &git,
            &["clone", terminal.repo_url.trim(), &local_str],
            None,
            Some((log, "git")),
            None,
        )
        .await?;
        if !res.success() {
            return Err(format!(
                "git clone 失败 (ExitCode={}): {}",
                res.exit_code, res.stderr
            ));
        }
    }

    if !local_path.join("config").join("shared").is_dir()
        || !local_path.join("config").join("windows").is_dir()
    {
        return Err(format!(
            "仓库缺少 config/shared 或 config/windows 目录: {local_str}"
        ));
    }

    Ok(format!("仓库就绪 ({local_str})"))
}

async fn install_nerd_font_hklm(
    terminal: &TerminalSettingsConfig,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> Result<String, String> {
    if win32_native::is_font_registered_in_hklm(&terminal.nerd_font_family_check) {
        return Ok(format!(
            "已检测到机器级注册 ({})",
            terminal.nerd_font_family_check
        ));
    }

    let raw_url = if terminal.nerd_font_release_tag.eq_ignore_ascii_case("latest") {
        format!(
            "https://github.com/ryanoasis/nerd-fonts/releases/latest/download/{}",
            terminal.nerd_font_zip_name
        )
    } else {
        format!(
            "https://github.com/ryanoasis/nerd-fonts/releases/download/{}/{}",
            terminal.nerd_font_release_tag, terminal.nerd_font_zip_name
        )
    };

    let download_url = network::rewrite_github_url(&raw_url, &network_cfg.git_hub_mirror_prefix);
    let temp_root = std::env::temp_dir()
        .join("WocowWinDevSettings")
        .join("fonts");
    let zip_path = temp_root.join(&terminal.nerd_font_zip_name);
    let stem = Path::new(&terminal.nerd_font_zip_name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "NerdFont".to_string());
    let extract_dir = temp_root.join(&stem);

    fs::create_dir_all(&temp_root).map_err(|e| e.to_string())?;
    log.info("Terminal", format!("正在下载 Nerd Font: {download_url}"));
    log.emit_status(format!("正在下载字体 {}...", terminal.nerd_font_zip_name));

    let client = network::create_http_client(network_cfg)?;
    network::download_file(&client, &download_url, &zip_path, |_| {}).await?;

    if extract_dir.exists() {
        let _ = fs::remove_dir_all(&extract_dir);
    }
    fs::create_dir_all(&extract_dir).map_err(|e| e.to_string())?;

    log.emit_status("正在解压并注册机器级字体 (HKLM)...");
    let zip_clone = zip_path.clone();
    let extract_clone = extract_dir.clone();
    tokio::task::spawn_blocking(move || extract_zip(&zip_clone, &extract_clone))
        .await
        .map_err(|e| e.to_string())??;

    let mut font_files = Vec::new();
    win32_native::collect_font_files(&extract_dir, &mut font_files);
    if font_files.is_empty() {
        return Err("下载的字体压缩包中未找到 .ttf/.otf 文件。".into());
    }

    let installed_count = if win32_native::is_running_as_administrator() {
        let mut cnt = 0usize;
        for f in &font_files {
            let reg_name = win32_native::install_machine_font(f)?;
            cnt += 1;
            log.info("Font", format!("已注册 HKLM 字体: {reg_name}"));
        }
        win32_native::broadcast_font_change();
        cnt
    } else {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("无法定位当前程序路径: {e}"))?
            .to_string_lossy()
            .to_string();
        let extract_str = extract_dir.to_string_lossy().to_string();
        log.info(
            "Font",
            format!(
                "正在按需弹出 UAC 提权注册 {} 个机器级字体文件 (HKLM)...",
                font_files.len()
            ),
        );
        let exit_code = run_elevated(exe_path, format!("--install-fonts \"{extract_str}\"")).await?;
        if exit_code != 0 {
            return Err(format!(
                "提权安装机器级字体失败 (ExitCode={exit_code})，请确认已允许 UAC 提示。"
            ));
        }
        font_files.len()
    };

    Ok(format!("已安装并注册 {installed_count} 个机器级字体文件 (HKLM)"))
}

fn extract_zip(zip_path: &Path, dest_dir: &Path) -> Result<(), String> {
    let file = fs::File::open(zip_path).map_err(|e| format!("打开字体压缩包失败: {e}"))?;
    let mut archive =
        zip::ZipArchive::new(file).map_err(|e| format!("解析字体压缩包失败: {e}"))?;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let Some(enclosed) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            continue;
        };
        let out_path = dest_dir.join(enclosed);
        if entry.is_dir() {
            fs::create_dir_all(&out_path).map_err(|e| e.to_string())?;
        } else {
            if let Some(parent) = out_path.parent() {
                fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut out_file = fs::File::create(&out_path).map_err(|e| e.to_string())?;
            io::copy(&mut entry, &mut out_file).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

async fn install_powershell_modules(log: &LogService) -> Result<String, String> {
    refresh_process_path();
    let pwsh = find_executable("pwsh")
        .ok_or_else(|| "未找到 PowerShell 7 (pwsh.exe)，请先安装 PowerShell 7 最新版。".to_string())?;

    let script = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
if (Get-PSRepository -Name PSGallery -ErrorAction SilentlyContinue) {
    Set-PSRepository -Name PSGallery -InstallationPolicy Trusted -ErrorAction SilentlyContinue
}
foreach ($m in 'Terminal-Icons', 'PSFzf') {
    if (-not (Get-Module -ListAvailable -Name $m)) {
        Write-Output "Installing module: $m"
        Install-Module -Name $m -Repository PSGallery -Scope CurrentUser -Force -AllowClobber
    } else {
        Write-Output "Module already installed: $m"
    }
}
"#;

    let encoded = encode_powershell_command(script);
    let res = run_process(
        &pwsh,
        &["-NoProfile", "-NonInteractive", "-EncodedCommand", &encoded],
        None,
        Some((log, "pwsh-modules")),
        None,
    )
    .await?;

    if !res.success() {
        return Err(format!(
            "PS 模块安装失败 (ExitCode={}): {}",
            res.exit_code, res.stderr
        ));
    }

    Ok("Terminal-Icons & PSFzf 已就绪".to_string())
}

async fn deploy_config_files(
    terminal: &TerminalSettingsConfig,
    config_service: &ConfigService,
    log: &LogService,
) -> Result<String, String> {
    refresh_process_path();
    let pwsh = find_executable("pwsh")
        .ok_or_else(|| "未找到 PowerShell 7 (pwsh.exe)，无法解析 PS7 $PROFILE 路径。".to_string())?;

    let local_repo = resolve_local_repo_path(terminal, config_service.base_dir());
    let shared_dir = local_repo.join("config").join("shared");
    let win_dir = local_repo.join("config").join("windows");
    if !shared_dir.is_dir() || !win_dir.is_dir() {
        return Err("请先执行“同步 wocowterm-settings 仓库”步骤。".into());
    }

    let prof_res = run_process(
        &pwsh,
        &["-NoProfile", "-NonInteractive", "-Command", "$PROFILE"],
        None,
        None,
        None,
    )
    .await?;
    let profile_path_str = prof_res
        .stdout
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or_default()
        .to_string();
    if profile_path_str.is_empty() {
        return Err("无法通过 pwsh.exe 解析 $PROFILE 路径。".into());
    }

    let profile_path = PathBuf::from(&profile_path_str);
    let home = std::env::var("USERPROFILE").map_err(|_| "无法获取 USERPROFILE")?;
    let app_data = std::env::var("APPDATA").map_err(|_| "无法获取 APPDATA")?;

    let home_p = Path::new(&home);
    let cfg_dir = home_p.join(".config");
    let posh_dir = home_p.join(".poshthemes");
    let ff_dir = cfg_dir.join("fastfetch");
    let bat_theme_dir = Path::new(&app_data).join("bat").join("themes");

    if let Some(parent) = profile_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&cfg_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&posh_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&ff_dir).map_err(|e| e.to_string())?;
    fs::create_dir_all(&bat_theme_dir).map_err(|e| e.to_string())?;

    if profile_path.is_file() {
        let local_bak = format!("{profile_path_str}.bak");
        let _ = fs::copy(&profile_path, &local_bak);
        let stamp = Local::now().format("%Y%m%d-%H%M%S");
        let _ = fs::copy(
            &profile_path,
            config_service
                .backups_dir()
                .join(format!("profile-{stamp}.ps1.bak")),
        );
        log.info("Terminal", format!("已备份原 $PROFILE -> {local_bak}"));
    }

    fs::copy(win_dir.join("Microsoft.PowerShell_profile.ps1"), &profile_path)
        .map_err(|e| format!("复制 PowerShell Profile 失败: {e}"))?;
    fs::copy(shared_dir.join("starship.toml"), cfg_dir.join("starship.toml"))
        .map_err(|e| format!("复制 starship.toml 失败: {e}"))?;
    fs::copy(
        shared_dir.join("catppuccin_mocha.omp.json"),
        cfg_dir.join("catppuccin_mocha.omp.json"),
    )
    .map_err(|e| format!("复制 catppuccin_mocha.omp.json 失败: {e}"))?;
    fs::copy(
        shared_dir.join("powerlevel10k_rainbow.omp.json"),
        posh_dir.join("powerlevel10k_rainbow.omp.json"),
    )
    .map_err(|e| format!("复制 powerlevel10k_rainbow.omp.json 失败: {e}"))?;
    fs::copy(shared_dir.join("fastfetch.jsonc"), ff_dir.join("config.jsonc"))
        .map_err(|e| format!("复制 fastfetch.jsonc 失败: {e}"))?;
    fs::copy(
        shared_dir.join("Catppuccin Mocha.tmTheme"),
        bat_theme_dir.join("Catppuccin Mocha.tmTheme"),
    )
    .map_err(|e| format!("复制 Catppuccin Mocha.tmTheme 失败: {e}"))?;

    if let Some(bat_exe) = find_executable("bat") {
        if let Ok(res) = run_process(&bat_exe, &["cache", "--build"], None, Some((log, "bat")), None).await {
            if !res.success() {
                log.warn(
                    "Terminal",
                    format!("bat cache --build 返回非零状态码: {}", res.stderr),
                );
            }
        }
    } else {
        log.warn(
            "Terminal",
            "未检测到 bat，跳过 bat cache --build（安装 bat 后可重新运行本步骤）。",
        );
    }

    let preset = if terminal.prompt_preset.trim().is_empty() {
        "rainbow".to_string()
    } else {
        terminal.prompt_preset.trim().to_ascii_lowercase()
    };
    fs::write(home_p.join(".prompt-engine"), preset.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(
        home_p.join(".winterm-repo"),
        local_repo.to_string_lossy().as_bytes(),
    )
    .map_err(|e| e.to_string())?;

    Ok(format!("配置已部署至 {profile_path_str}（预设={preset}）"))
}

async fn configure_git_delta(
    terminal: &TerminalSettingsConfig,
    config_service: &ConfigService,
    log: &LogService,
) -> Result<String, String> {
    refresh_process_path();
    let git = find_executable("git").ok_or_else(|| "未检测到 git.exe。".to_string())?;

    let local_repo = resolve_local_repo_path(terminal, config_service.base_dir());
    let delta_path = local_repo.join("config").join("shared").join("gitconfig-delta");
    if !delta_path.is_file() {
        return Err("找不到 shared/gitconfig-delta，请先同步仓库。".into());
    }

    let git_include = delta_path.to_string_lossy().replace('\\', "/");
    let existing = run_process(
        &git,
        &["config", "--global", "--get-all", "include.path"],
        None,
        None,
        None,
    )
    .await?;

    let already = existing
        .stdout
        .lines()
        .any(|l| l.trim().eq_ignore_ascii_case(&git_include));

    if !already {
        let add_res = run_process(
            &git,
            &["config", "--global", "--add", "include.path", &git_include],
            None,
            Some((log, "git")),
            None,
        )
        .await?;
        if !add_res.success() {
            return Err(format!("配置 git include.path 失败: {}", add_res.stderr));
        }
    }

    Ok(format!("git delta 已关联 -> {git_include}"))
}

async fn configure_windows_terminal(
    terminal: &TerminalSettingsConfig,
    config_service: &ConfigService,
    log: &LogService,
) -> Result<String, String> {
    let local_repo = resolve_local_repo_path(terminal, config_service.base_dir());
    let defaults_path = local_repo
        .join("config")
        .join("windows")
        .join("windows-terminal-defaults.jsonc");
    if !defaults_path.is_file() {
        return Err("找不到 windows-terminal-defaults.jsonc，请先同步仓库。".into());
    }

    let wt_path = ensure_wt_settings_initialized(log).await?;

    let existing_json = if wt_path.is_file() {
        let stamp = Local::now().format("%Y%m%d%H%M%S");
        let local_bak = format!("{}.bak-{stamp}", wt_path.display());
        let _ = fs::copy(&wt_path, &local_bak);
        let _ = fs::copy(
            &wt_path,
            config_service
                .backups_dir()
                .join(format!("wt-settings-{stamp}.json.bak")),
        );
        log.info(
            "Terminal",
            format!("已备份 Windows Terminal settings.json -> {local_bak}"),
        );
        fs::read_to_string(&wt_path).map_err(|e| e.to_string())?
    } else {
        if let Some(parent) = wt_path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        "{}".to_string()
    };

    let defaults_jsonc = fs::read_to_string(&defaults_path).map_err(|e| e.to_string())?;
    let merged = merge_windows_terminal_settings_json(
        &existing_json,
        &defaults_jsonc,
        terminal.set_power_shell7_as_wt_default,
    )?;

    fs::write(&wt_path, merged.as_bytes()).map_err(|e| e.to_string())?;

    Ok(if terminal.set_power_shell7_as_wt_default {
        "WT 配色/字体已合并，且默认终端已切为 PowerShell 7".to_string()
    } else {
        "WT 配色/字体已合并（UTF-8 无 BOM）".to_string()
    })
}

async fn ensure_wt_settings_initialized(log: &LogService) -> Result<PathBuf, String> {
    if let Some(p) = find_windows_terminal_settings_path() {
        if p.is_file() {
            return Ok(p);
        }
    }

    refresh_process_path();
    let Some(wt_exe) = find_executable("wt") else {
        if let Some(p) = find_windows_terminal_settings_path() {
            return Ok(p);
        }
        return Err("未检测到 Windows Terminal (wt.exe) 及 settings.json，请先安装 Windows Terminal。".into());
    };

    log.info(
        "Terminal",
        "未检测到 Windows Terminal settings.json，正在静默拉起 wt.exe 完成首次初始化...",
    );
    log.emit_status("正在初始化 Windows Terminal 配置文件...");

    let _ = std::process::Command::new("cmd.exe")
        .args(["/c", "start", "/min", "", &wt_exe])
        .spawn();

    for _ in 0..24 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        if let Some(p) = find_windows_terminal_settings_path() {
            if let Ok(meta) = fs::metadata(&p) {
                if meta.len() > 10 {
                    tokio::time::sleep(Duration::from_millis(400)).await;
                    log.success(
                        "Terminal",
                        format!("Windows Terminal 首次初始化成功: {}", p.display()),
                    );
                    return Ok(p);
                }
            }
        }
    }

    find_windows_terminal_settings_path().ok_or_else(|| {
        "Windows Terminal 自动初始化未能生成 settings.json，请手动打开一次 Windows Terminal 后重试。".into()
    })
}

/// Strips single-line `//`, block `/* */` comments and trailing commas outside string literals so JSONC parses cleanly.
pub fn strip_jsonc(input: &str) -> String {
    let s = input.trim_start_matches('\u{feff}');
    let chars: Vec<char> = s.chars().collect();
    let mut no_comments = String::with_capacity(s.len());
    let mut i = 0;
    let mut in_string = false;
    let mut escaped = false;

    while i < chars.len() {
        let c = chars[i];
        if in_string {
            no_comments.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            i += 1;
            continue;
        }

        if c == '"' {
            in_string = true;
            no_comments.push(c);
            i += 1;
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            i += 2;
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && i + 1 < chars.len() && chars[i + 1] == '*' {
            i += 2;
            while i + 1 < chars.len() && !(chars[i] == '*' && chars[i + 1] == '/') {
                i += 1;
            }
            i = (i + 2).min(chars.len());
        } else {
            no_comments.push(c);
            i += 1;
        }
    }

    // Remove trailing commas before } or ]
    let nc: Vec<char> = no_comments.chars().collect();
    let mut out = String::with_capacity(no_comments.len());
    let mut j = 0;
    in_string = false;
    escaped = false;

    while j < nc.len() {
        let c = nc[j];
        if in_string {
            out.push(c);
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_string = false;
            }
            j += 1;
            continue;
        }

        if c == '"' {
            in_string = true;
            out.push(c);
            j += 1;
        } else if c == ',' {
            let mut k = j + 1;
            while k < nc.len() && nc[k].is_whitespace() {
                k += 1;
            }
            if k < nc.len() && (nc[k] == '}' || nc[k] == ']') {
                j += 1; // skip trailing comma
            } else {
                out.push(c);
                j += 1;
            }
        } else {
            out.push(c);
            j += 1;
        }
    }

    out
}

pub fn merge_windows_terminal_settings_json(
    existing_json: &str,
    defaults_jsonc: &str,
    set_ps7_default: bool,
) -> Result<String, String> {
    let cleaned_existing = strip_jsonc(if existing_json.trim().is_empty() {
        "{}"
    } else {
        existing_json
    });
    let mut root: Value = serde_json::from_str(&cleaned_existing)
        .map_err(|e| format!("解析现有 Windows Terminal settings.json 失败: {e}"))?;
    if !root.is_object() {
        root = Value::Object(Map::new());
    }

    let cleaned_defaults = strip_jsonc(defaults_jsonc);
    let defaults_doc: Value = serde_json::from_str(&cleaned_defaults)
        .map_err(|e| format!("无法解析 windows-terminal-defaults.jsonc: {e}"))?;

    let root_obj = root.as_object_mut().unwrap();

    if !root_obj.get("profiles").map(|v| v.is_object()).unwrap_or(false) {
        root_obj.insert("profiles".into(), Value::Object(Map::new()));
    }
    let profiles = root_obj.get_mut("profiles").unwrap().as_object_mut().unwrap();

    if !profiles.get("defaults").map(|v| v.is_object()).unwrap_or(false) {
        profiles.insert("defaults".into(), Value::Object(Map::new()));
    }
    let prof_defaults = profiles.get_mut("defaults").unwrap().as_object_mut().unwrap();

    prof_defaults.insert(
        "font".into(),
        json!({
            "face": "JetBrainsMono NF",
            "size": 11.0,
            "weight": "normal"
        }),
    );
    prof_defaults.insert("colorScheme".into(), json!("Catppuccin Mocha"));
    prof_defaults.insert("padding".into(), json!("12"));
    prof_defaults.insert("antialiasingMode".into(), json!("grayscale"));
    prof_defaults.insert("cursorShape".into(), json!("filledBox"));
    prof_defaults.insert("useAcrylic".into(), json!(false));
    prof_defaults.insert("opacity".into(), json!(97));
    prof_defaults.insert("scrollbarState".into(), json!("hidden"));
    prof_defaults.insert("snapOnInput".into(), json!(true));

    if set_ps7_default {
        if !profiles.get("list").map(|v| v.is_array()).unwrap_or(false) {
            profiles.insert("list".into(), Value::Array(Vec::new()));
        }
        let list = profiles.get_mut("list").unwrap().as_array_mut().unwrap();

        let mut ps7_guid: Option<String> = None;
        for entry in list.iter_mut() {
            let Some(obj) = entry.as_object_mut() else {
                continue;
            };
            let source = obj
                .get("source")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let guid = obj
                .get("guid")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let cmd = obj
                .get("commandline")
                .and_then(|v| v.as_str())
                .unwrap_or_default();

            if source.eq_ignore_ascii_case(POWERSHELL_CORE_SOURCE)
                || guid.eq_ignore_ascii_case(POWERSHELL_CORE_PROFILE_GUID)
                || cmd.to_ascii_lowercase().contains("pwsh")
            {
                ps7_guid = Some(if guid.is_empty() {
                    POWERSHELL_CORE_PROFILE_GUID.to_string()
                } else {
                    guid
                });
                obj.insert("hidden".into(), json!(false));
                break;
            }
        }

        let final_guid = match ps7_guid {
            Some(g) => g,
            None => {
                list.push(json!({
                    "guid": POWERSHELL_CORE_PROFILE_GUID,
                    "hidden": false,
                    "name": "PowerShell",
                    "source": POWERSHELL_CORE_SOURCE
                }));
                POWERSHELL_CORE_PROFILE_GUID.to_string()
            }
        };

        root_obj.insert("defaultProfile".into(), json!(final_guid));
    }

    if !root_obj.get("schemes").map(|v| v.is_array()).unwrap_or(false) {
        root_obj.insert("schemes".into(), Value::Array(Vec::new()));
    }
    let schemes = root_obj.get_mut("schemes").unwrap().as_array_mut().unwrap();

    if let Some(cat_scheme) = defaults_doc
        .get("schemes")
        .and_then(|v| v.as_array())
        .and_then(|arr| arr.first())
    {
        let exists = schemes.iter().any(|s| {
            s.get("name")
                .and_then(|n| n.as_str())
                .map(|n| n.eq_ignore_ascii_case("Catppuccin Mocha"))
                .unwrap_or(false)
        });
        if !exists {
            schemes.push(cat_scheme.clone());
        }
    }

    serde_json::to_string_pretty(&root).map_err(|e| e.to_string())
}
