use crate::log_service::LogService;
use crate::models::{
    InstallStatus, NetworkSettingsConfig, SoftwareInstallSource, SoftwareItemConfig,
    SoftwareStatusResult,
};
use crate::network;
use crate::process_runner::{find_executable, refresh_process_path, run_elevated, run_process};
use crate::pwsh_install;
use crate::win32_native;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

const WINGET_ALREADY_INSTALLED: i32 = -1978335189; // 0x8A15002B
const WINGET_NO_UPGRADE_AVAILABLE: i32 = -1978335212; // 0x8A150014
const WINGET_UPDATE_NOT_APPLICABLE: i32 = -1978335188; // 0x8A15002C
const WINGET_ADMIN_PROHIBITED: i32 = -1978335107; // 0x8A15007D

pub fn build_proxy_env(network_cfg: &NetworkSettingsConfig) -> Option<HashMap<String, String>> {
    if !network_cfg.enable_proxy || network_cfg.proxy_url.trim().is_empty() {
        return None;
    }
    let p = network_cfg.proxy_url.trim().to_string();
    let mut map = HashMap::new();
    map.insert("HTTP_PROXY".to_string(), p.clone());
    map.insert("HTTPS_PROXY".to_string(), p.clone());
    map.insert("ALL_PROXY".to_string(), p);
    Some(map)
}

pub fn format_winget_error(exit_code: i32, stdout: &str, stderr: &str) -> String {
    let hex = format!("0x{:08X}", exit_code as u32);
    let reason = match exit_code {
        -1978335216 => "安装包哈希校验不匹配（下载不完整或上游刚更新）",
        -1978335215 => "网络下载失败或连接超时（可开启代理后重试）",
        -1978335211 => "未找到适用于当前系统的安装包或架构",
        -1978335191 => "安装包执行失败或被安全软件拦截",
        -1978335164 => "winget 软件源连接/索引更新失败",
        -1978335147 | -1978335146 => "安装程序被占用或系统需要重启后继续",
        WINGET_ADMIN_PROHIBITED => {
            "winget 禁止在管理员上下文中安装用户级便携包，请以普通用户身份运行本软件"
        }
        _ => "",
    };

    if !reason.is_empty() {
        return format!("{reason} ({hex})");
    }

    let source_text = if stderr.trim().is_empty() {
        stdout
    } else {
        stderr
    };
    let last_line = source_text
        .lines()
        .map(str::trim)
        .filter(|l| {
            l.len() > 2
                && !l
                    .chars()
                    .all(|c| matches!(c, '-' | '\\' | '|' | '/' | '█' | '▒'))
        })
        .last();

    match last_line {
        Some(line) => format!("{line} ({hex})"),
        None => format!("winget 退出码 {exit_code} ({hex})"),
    }
}

pub async fn detect_one(item: &SoftwareItemConfig, log: &LogService) -> SoftwareStatusResult {
    if item.source == SoftwareInstallSource::PowerShell7Msi {
        let info = pwsh_install::detect_installed(log).await;
        return if info.is_installed {
            SoftwareStatusResult {
                id: item.id.clone(),
                status: InstallStatus::Installed,
                installed_version: info.raw_version.clone(),
                status_message: format!("已安装 ({})", info.raw_version),
            }
        } else {
            SoftwareStatusResult {
                id: item.id.clone(),
                status: InstallStatus::NotInstalled,
                installed_version: info.raw_version,
                status_message: "未安装（点击安装最新稳定版）".to_string(),
            }
        };
    }

    if item.detect_command.trim().eq_ignore_ascii_case("python") || !item.pip_packages.is_empty() {
        return detect_python_item(item).await;
    }

    if !item.detect_command.trim().is_empty() {
        let cmd = item.detect_command.trim();
        if cmd.eq_ignore_ascii_case("vswhere-vc") {
            if let Some(ver) = detect_msvc_build_tools().await {
                return SoftwareStatusResult {
                    id: item.id.clone(),
                    status: InstallStatus::Installed,
                    installed_version: ver.clone(),
                    status_message: format!("已安装 (MSVC {ver})"),
                };
            }
            return SoftwareStatusResult {
                id: item.id.clone(),
                status: InstallStatus::NotInstalled,
                installed_version: "-".to_string(),
                status_message: "未安装 C++ VCTools".to_string(),
            };
        }

        if cmd.eq_ignore_ascii_case("webview2-reg") {
            if let Some(ver) = detect_webview2_version() {
                return SoftwareStatusResult {
                    id: item.id.clone(),
                    status: InstallStatus::Installed,
                    installed_version: ver.clone(),
                    status_message: format!("已安装 ({ver})"),
                };
            }
            return SoftwareStatusResult {
                id: item.id.clone(),
                status: InstallStatus::NotInstalled,
                installed_version: "-".to_string(),
                status_message: "未安装".to_string(),
            };
        }

        if let Some(exe) = find_executable(cmd) {
            let fname = Path::new(&exe)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| cmd.to_string());
            return SoftwareStatusResult {
                id: item.id.clone(),
                status: InstallStatus::Installed,
                installed_version: "已就绪".to_string(),
                status_message: format!("已安装 ({fname})"),
            };
        }
    }

    if item.source == SoftwareInstallSource::Winget && !item.winget_id.trim().is_empty() {
        if let Some(winget) = find_executable("winget") {
            let args = [
                "list",
                "--id",
                item.winget_id.trim(),
                "--exact",
                "--accept-source-agreements",
                "--disable-interactivity",
            ];
            if let Ok(res) = run_process(&winget, &args, None, None, None).await {
                if res.exit_code == 0
                    && res
                        .stdout
                        .to_ascii_lowercase()
                        .contains(&item.winget_id.trim().to_ascii_lowercase())
                {
                    return SoftwareStatusResult {
                        id: item.id.clone(),
                        status: InstallStatus::Installed,
                        installed_version: "winget 已装".to_string(),
                        status_message: "已通过 winget 检测到".to_string(),
                    };
                }
            }
        }
    }

    SoftwareStatusResult {
        id: item.id.clone(),
        status: InstallStatus::NotInstalled,
        installed_version: "-".to_string(),
        status_message: "未安装".to_string(),
    }
}

pub async fn detect_all(
    items: &[SoftwareItemConfig],
    log: &LogService,
) -> Vec<SoftwareStatusResult> {
    refresh_process_path();
    let mut results = Vec::with_capacity(items.len());
    for item in items {
        results.push(detect_one(item, log).await);
    }
    results
}

pub async fn install_one(
    item: &SoftwareItemConfig,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> SoftwareStatusResult {
    log.emit_status(format!("正在安装 {}...", item.name));

    let (ok, detail) = match item.source {
        SoftwareInstallSource::PowerShell7Msi => {
            pwsh_install::ensure_powershell7_latest(network_cfg, log).await
        }
        SoftwareInstallSource::Winget => install_via_winget(item, network_cfg, log).await,
        SoftwareInstallSource::CustomUrl => install_via_custom_url(item, network_cfg, log).await,
    };

    refresh_process_path();
    if ok {
        let mut final_detail = detail;
        if !item.pip_packages.is_empty() {
            let clean_pkgs: Vec<String> = item
                .pip_packages
                .iter()
                .map(|p| p.trim().to_string())
                .filter(|p| !p.is_empty())
                .collect();
            if !clean_pkgs.is_empty() {
                log.emit_status(format!(
                    "正在为 {} 安装 pip 常用库 ({} 个)...",
                    item.name,
                    clean_pkgs.len()
                ));
                let Some((py_exe, py_ver)) = detect_python_executable(&item.winget_id).await else {
                    let msg = "Python 安装后未定位到有效的 python.exe，请重开程序后重试 pip 库安装"
                        .to_string();
                    log.error("Software", format!("{}: {msg}", item.name));
                    return SoftwareStatusResult {
                        id: item.id.clone(),
                        status: InstallStatus::Failed,
                        installed_version: "-".to_string(),
                        status_message: msg,
                    };
                };

                log.info(
                    "Software",
                    format!(
                        "使用 Python {py_ver} ({py_exe}) 安装 {} 个 pip 库: {}",
                        clean_pkgs.len(),
                        clean_pkgs.join(", ")
                    ),
                );
                let (pip_ok, pip_detail) =
                    install_pip_packages(&py_exe, &clean_pkgs, network_cfg, log).await;
                if !pip_ok {
                    let msg = format!("Python {py_ver} 已安装，但 pip 库安装失败: {pip_detail}");
                    log.error("Software", format!("{}: {msg}", item.name));
                    return SoftwareStatusResult {
                        id: item.id.clone(),
                        status: InstallStatus::Failed,
                        installed_version: py_ver,
                        status_message: msg,
                    };
                }
                final_detail = format!("Python {py_ver} 与 {} 个 pip 库安装完成", clean_pkgs.len());
            }
        }

        let mut status = detect_one(item, log).await;
        if status.status != InstallStatus::Installed && item.pip_packages.is_empty() {
            status.status = InstallStatus::Installed;
            status.status_message = final_detail.clone();
        }
        log.success("Software", format!("{}: {final_detail}", item.name));
        status
    } else {
        log.error("Software", format!("{} 安装失败: {detail}", item.name));
        SoftwareStatusResult {
            id: item.id.clone(),
            status: InstallStatus::Failed,
            installed_version: "-".to_string(),
            status_message: detail,
        }
    }
}

async fn install_via_winget(
    cfg: &SoftwareItemConfig,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> (bool, String) {
    let id = cfg.winget_id.trim();
    if id.is_empty() {
        return (false, "未配置 Winget ID".to_string());
    }

    let Some(winget) = find_executable("winget") else {
        return (false, "未找到 winget.exe，请先安装 Microsoft App Installer".to_string());
    };

    let extra_env = build_proxy_env(network_cfg);
    let override_args = cfg.winget_override_args.trim();
    let mut base_args: Vec<&str> = vec![
        "install",
        "--id",
        id,
        "--exact",
        "--source",
        "winget",
        "--accept-source-agreements",
        "--accept-package-agreements",
        "--disable-interactivity",
    ];
    if override_args.is_empty() {
        base_args.push("--silent");
    } else {
        base_args.push("--override");
        base_args.push(override_args);
    }

    let mut args_with_proxy = base_args.clone();
    let trimmed_proxy = network_cfg.proxy_url.trim();
    let used_proxy_flag = if network_cfg.enable_proxy
        && (trimmed_proxy.to_ascii_lowercase().starts_with("http://")
            || trimmed_proxy.to_ascii_lowercase().starts_with("https://"))
    {
        args_with_proxy.push("--proxy");
        args_with_proxy.push(trimmed_proxy);
        true
    } else {
        false
    };

    let log_src = format!("winget/{id}");
    log.info("Software", format!("winget 安装 {} ({id})...", cfg.name));

    let mut res = match run_process(
        &winget,
        &args_with_proxy,
        None,
        Some((log, &log_src)),
        extra_env.as_ref(),
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return (false, e),
    };

    if used_proxy_flag
        && !res.success()
        && (res.stdout.to_ascii_lowercase().contains("--proxy")
            || res.stderr.to_ascii_lowercase().contains("--proxy"))
    {
        log.warn(
            "Software",
            "当前 winget 版本不支持 --proxy 参数，将改用环境变量代理重试...",
        );
        if let Ok(retry) = run_process(
            &winget,
            &base_args,
            None,
            Some((log, &log_src)),
            extra_env.as_ref(),
        )
        .await
        {
            res = retry;
        }
    }

    let out_low = res.stdout.to_ascii_lowercase();
    if res.exit_code == 0
        || res.exit_code == WINGET_ALREADY_INSTALLED
        || res.exit_code == WINGET_NO_UPGRADE_AVAILABLE
        || res.exit_code == WINGET_UPDATE_NOT_APPLICABLE
        || res.stdout.contains("已安装")
        || out_low.contains("already installed")
    {
        (true, "安装/校验成功".to_string())
    } else {
        (false, format_winget_error(res.exit_code, &res.stdout, &res.stderr))
    }
}

async fn install_via_custom_url(
    cfg: &SoftwareItemConfig,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> (bool, String) {
    let raw_url = cfg.custom_download_url.trim();
    if raw_url.is_empty() {
        return (false, "未配置下载链接".to_string());
    }

    let url = network::rewrite_github_url(raw_url, &network_cfg.git_hub_mirror_prefix);
    let file_name = reqwest::Url::parse(raw_url)
        .ok()
        .and_then(|u| {
            u.path_segments()
                .and_then(|mut s| s.next_back())
                .map(|s| s.to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("{}-installer.exe", cfg.id));

    let temp_path = std::env::temp_dir()
        .join("WocowWinKit")
        .join(&file_name);

    log.info("Software", format!("正在下载 {}: {url}", cfg.name));
    log.emit_status(format!("正在下载 {}...", cfg.name));

    let client = match network::create_http_client(network_cfg) {
        Ok(c) => c,
        Err(e) => return (false, e),
    };

    if let Err(e) = network::download_file(&client, &url, &temp_path, |_| {}).await {
        return (false, e);
    }

    log.emit_status(format!("正在安装 {}...", cfg.name));
    let temp_str = temp_path.to_string_lossy().to_string();

    let exit_code = if temp_str.to_ascii_lowercase().ends_with(".msi") {
        let msi_args = format!("/package \"{temp_str}\" /quiet /norestart {}", cfg.silent_args)
            .trim()
            .to_string();
        if win32_native::is_running_as_administrator() {
            match run_process(
                "msiexec.exe",
                &["/package", &temp_str, "/quiet", "/norestart"],
                None,
                Some((log, &cfg.name)),
                None,
            )
            .await
            {
                Ok(r) => r.exit_code,
                Err(e) => return (false, e),
            }
        } else {
            match run_elevated("msiexec.exe".to_string(), msi_args).await {
                Ok(code) => code,
                Err(e) => return (false, e),
            }
        }
    } else {
        let split_args: Vec<&str> = cfg.silent_args.split_whitespace().collect();
        match run_process(&temp_str, &split_args, None, Some((log, &cfg.name)), None).await {
            Ok(r) => r.exit_code,
            Err(e) => return (false, e),
        }
    };

    if exit_code == 0 || exit_code == 3010 {
        (true, format!("自定义安装完成 (ExitCode={exit_code})"))
    } else {
        (false, format!("安装程序返回错误码 {exit_code}"))
    }
}

async fn detect_msvc_build_tools() -> Option<String> {
    let pf86 =
        std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
    let vswhere = Path::new(&pf86)
        .join("Microsoft Visual Studio")
        .join("Installer")
        .join("vswhere.exe");
    if !vswhere.is_file() {
        return None;
    }

    let vswhere_str = vswhere.to_string_lossy().to_string();
    let res = run_process(
        &vswhere_str,
        &[
            "-latest",
            "-products",
            "*",
            "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
            "-property",
            "installationVersion",
        ],
        None,
        None,
        None,
    )
    .await
    .ok()?;

    if !res.success() {
        return None;
    }

    res.stdout
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(|s| s.to_string())
}

fn detect_webview2_version() -> Option<String> {
    const KEY_WOW64: &str =
        r"SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";
    const KEY_USER: &str =
        r"SOFTWARE\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}";

    let roots = [
        (RegKey::predef(HKEY_LOCAL_MACHINE), KEY_WOW64),
        (RegKey::predef(HKEY_LOCAL_MACHINE), KEY_USER),
        (RegKey::predef(HKEY_CURRENT_USER), KEY_USER),
    ];

    for (root, subkey) in roots {
        if let Ok(key) = root.open_subkey_with_flags(subkey, KEY_READ) {
            if let Ok(pv) = key.get_value::<String, _>("pv") {
                let trimmed = pv.trim();
                if !trimmed.is_empty() && trimmed != "0.0.0.0" {
                    return Some(trimmed.to_string());
                }
            }
        }
    }

    None
}

pub fn preferred_python_dir_tag(winget_id: &str) -> Option<String> {
    let trimmed = winget_id.trim();
    let lower = trimmed.to_ascii_lowercase();
    let ver = lower.strip_prefix("python.python.")?;
    let digits: String = ver.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() >= 2 {
        Some(digits)
    } else {
        None
    }
}

pub fn parse_python_version_output(stdout: &str, stderr: &str) -> Option<String> {
    let combined = if stdout.trim().is_empty() {
        stderr
    } else {
        stdout
    };
    for line in combined.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Python ") {
            let ver = rest.split_whitespace().next().unwrap_or("").trim();
            if ver.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                return Some(ver.to_string());
            }
        }
    }
    None
}

pub fn parse_missing_pip_output(stdout: &str) -> Option<Vec<String>> {
    const MARKER: &str = "WOCOW_MISSING:";
    for line in stdout.lines() {
        if let Some(rest) = line.trim().strip_prefix(MARKER) {
            let trimmed = rest.trim();
            if trimmed.is_empty() {
                return Some(Vec::new());
            }
            let list = trimmed
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
                .collect();
            return Some(list);
        }
    }
    None
}

fn parse_version_sort_key(text: &str) -> (u32, u32, u32) {
    let nums: Vec<u32> = text
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect();
    (
        nums.first().copied().unwrap_or(0),
        nums.get(1).copied().unwrap_or(0),
        nums.get(2).copied().unwrap_or(0),
    )
}

fn scan_python_subdirs(parent: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut found: Vec<((u32, u32, u32), PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().to_string();
        let low = name.to_ascii_lowercase();
        if !low.starts_with("python") {
            continue;
        }
        let exe = path.join("python.exe");
        if exe.is_file() {
            let digits: String = low
                .trim_start_matches("python")
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            let key = if digits.len() >= 2 {
                let major = digits[..1].parse::<u32>().unwrap_or(0);
                let minor = digits[1..].parse::<u32>().unwrap_or(0);
                (major, minor, 0)
            } else {
                parse_version_sort_key(&name)
            };
            found.push((key, exe));
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, p)| p).collect()
}

fn scan_python_registry() -> Vec<PathBuf> {
    let mut found: Vec<((u32, u32, u32), PathBuf)> = Vec::new();
    for root in [
        RegKey::predef(HKEY_CURRENT_USER),
        RegKey::predef(HKEY_LOCAL_MACHINE),
    ] {
        let Ok(core) = root.open_subkey_with_flags(r"Software\Python\PythonCore", KEY_READ) else {
            continue;
        };
        for ver_name in core.enum_keys().flatten() {
            let Ok(ver_key) = core.open_subkey_with_flags(&ver_name, KEY_READ) else {
                continue;
            };
            let Ok(install_key) = ver_key.open_subkey_with_flags("InstallPath", KEY_READ) else {
                continue;
            };
            let exe = install_key
                .get_value::<String, _>("ExecutablePath")
                .ok()
                .map(|s| PathBuf::from(s.trim().trim_matches('"')))
                .or_else(|| {
                    install_key
                        .get_value::<String, _>("")
                        .ok()
                        .map(|dir| Path::new(dir.trim().trim_matches('"')).join("python.exe"))
                });
            if let Some(exe_path) = exe {
                if exe_path.is_file() {
                    found.push((parse_version_sort_key(&ver_name), exe_path));
                }
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|(_, p)| p).collect()
}

fn is_windows_apps_path(path: &Path) -> bool {
    path.to_string_lossy()
        .to_ascii_lowercase()
        .contains(r"\microsoft\windowsapps\")
}

fn collect_python_candidates(winget_id: &str) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut push_unique = |p: PathBuf| {
        if !p.is_file() {
            return;
        }
        let key = p.to_string_lossy().to_ascii_lowercase();
        if seen.insert(key) {
            candidates.push(p);
        }
    };

    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());

    // 1. Prefer the specific minor version configured in winget_id (e.g., Python.Python.3.13 -> Python313)
    if let Some(tag) = preferred_python_dir_tag(winget_id) {
        let dir_name = format!("Python{tag}");
        if !local_app.is_empty() {
            push_unique(
                Path::new(&local_app)
                    .join("Programs")
                    .join("Python")
                    .join(&dir_name)
                    .join("python.exe"),
            );
        }
        push_unique(Path::new(&pf).join(&dir_name).join("python.exe"));
        push_unique(Path::new(r"C:\").join(&dir_name).join("python.exe"));
    }

    // 2. Official Python registry entries (sorted newest first)
    for exe in scan_python_registry() {
        push_unique(exe);
    }

    // 3. Standard install directories (sorted newest first)
    if !local_app.is_empty() {
        for exe in scan_python_subdirs(&Path::new(&local_app).join("Programs").join("Python")) {
            push_unique(exe);
        }
    }
    for exe in scan_python_subdirs(Path::new(&pf)) {
        push_unique(exe);
    }
    for exe in scan_python_subdirs(Path::new(r"C:\")) {
        push_unique(exe);
    }

    // 4. PATH entries: real installs first, WindowsApps stubs last (always verified via --version)
    let mut windows_apps_candidates: Vec<PathBuf> = Vec::new();
    let path_env = std::env::var("PATH").unwrap_or_default();
    for raw_dir in path_env.split(';') {
        let dir = raw_dir.trim().trim_matches('"');
        if dir.is_empty() {
            continue;
        }
        let full = Path::new(dir).join("python.exe");
        if full.is_file() {
            if is_windows_apps_path(&full) {
                windows_apps_candidates.push(full);
            } else {
                push_unique(full);
            }
        }
    }

    for exe in windows_apps_candidates {
        push_unique(exe);
    }

    candidates
}

async fn verify_python_version(exe: &Path) -> Option<String> {
    let exe_str = exe.to_string_lossy().to_string();
    let res = run_process(&exe_str, &["--version"], None, None, None)
        .await
        .ok()?;
    if !res.success() {
        return None;
    }
    parse_python_version_output(&res.stdout, &res.stderr)
}

async fn detect_python_executable(winget_id: &str) -> Option<(String, String)> {
    for candidate in collect_python_candidates(winget_id) {
        if let Some(ver) = verify_python_version(&candidate).await {
            return Some((candidate.to_string_lossy().to_string(), ver));
        }
    }

    // Fallback: Python Launcher for Windows (py.exe)
    if let Some(py_launcher) = find_executable("py") {
        if let Ok(res) = run_process(
            &py_launcher,
            &["-3", "-c", "import sys; print(sys.executable)"],
            None,
            None,
            None,
        )
        .await
        {
            if res.success() {
                if let Some(line) = res.stdout.lines().map(str::trim).find(|l| !l.is_empty()) {
                    let path = PathBuf::from(line);
                    if path.is_file() {
                        if let Some(ver) = verify_python_version(&path).await {
                            return Some((path.to_string_lossy().to_string(), ver));
                        }
                    }
                }
            }
        }
    }

    None
}

async fn check_missing_pip_packages(
    python_exe: &str,
    packages: &[String],
) -> Result<Vec<String>, String> {
    let clean: Vec<&str> = packages
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if clean.is_empty() {
        return Ok(Vec::new());
    }

    const CHECK_SCRIPT: &str = r#"import importlib.metadata as m, re, sys
missing = []
for raw in sys.argv[1:]:
    name = re.split(r'[<>=!~;\[\s]', raw.strip(), 1)[0]
    if not name:
        continue
    try:
        m.distribution(name)
    except m.PackageNotFoundError:
        missing.append(name)
print("WOCOW_MISSING:" + ",".join(missing))"#;

    let mut args: Vec<&str> = Vec::with_capacity(clean.len() + 2);
    args.push("-c");
    args.push(CHECK_SCRIPT);
    args.extend(clean);

    let res = run_process(python_exe, &args, None, None, None).await?;
    if !res.success() {
        let detail = if res.stderr.is_empty() {
            res.stdout
        } else {
            res.stderr
        };
        return Err(detail
            .lines()
            .last()
            .unwrap_or("检测脚本执行失败")
            .to_string());
    }

    parse_missing_pip_output(&res.stdout).ok_or_else(|| "未解析到 pip 包检测输出".to_string())
}

async fn detect_python_item(item: &SoftwareItemConfig) -> SoftwareStatusResult {
    let clean_pkgs: Vec<String> = item
        .pip_packages
        .iter()
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();

    let Some((py_exe, py_ver)) = detect_python_executable(&item.winget_id).await else {
        let msg = if clean_pkgs.is_empty() {
            "未安装".to_string()
        } else {
            format!("未安装 (含 {} 个常用 pip 库)", clean_pkgs.len())
        };
        return SoftwareStatusResult {
            id: item.id.clone(),
            status: InstallStatus::NotInstalled,
            installed_version: "-".to_string(),
            status_message: msg,
        };
    };

    if clean_pkgs.is_empty() {
        return SoftwareStatusResult {
            id: item.id.clone(),
            status: InstallStatus::Installed,
            installed_version: py_ver.clone(),
            status_message: format!("已安装 (Python {py_ver})"),
        };
    }

    match check_missing_pip_packages(&py_exe, &clean_pkgs).await {
        Ok(missing) if missing.is_empty() => SoftwareStatusResult {
            id: item.id.clone(),
            status: InstallStatus::Installed,
            installed_version: py_ver.clone(),
            status_message: format!(
                "已安装 (Python {py_ver} · {}/{} 库已就绪)",
                clean_pkgs.len(),
                clean_pkgs.len()
            ),
        },
        Ok(missing) => {
            let preview = if missing.len() <= 3 {
                missing.join(", ")
            } else {
                format!("{} 等", missing[..3].join(", "))
            };
            SoftwareStatusResult {
                id: item.id.clone(),
                status: InstallStatus::UpgradeNeeded,
                installed_version: py_ver.clone(),
                status_message: format!(
                    "Python {py_ver} 已装，缺 {} 个库 ({preview})",
                    missing.len()
                ),
            }
        }
        Err(err) => SoftwareStatusResult {
            id: item.id.clone(),
            status: InstallStatus::UpgradeNeeded,
            installed_version: py_ver.clone(),
            status_message: format!("Python {py_ver} 已装，库检测失败 ({err})"),
        },
    }
}

async fn install_pip_packages(
    python_exe: &str,
    packages: &[String],
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> (bool, String) {
    let extra_env = build_proxy_env(network_cfg);

    // Ensure pip module is available
    let pip_check = run_process(
        python_exe,
        &["-m", "pip", "--version"],
        None,
        None,
        extra_env.as_ref(),
    )
    .await;
    if !matches!(pip_check, Ok(ref r) if r.success()) {
        log.info("Software", "未检测到 pip，正在执行 python -m ensurepip --upgrade...");
        let _ = run_process(
            python_exe,
            &["-m", "ensurepip", "--upgrade"],
            None,
            Some((log, "pip/ensurepip")),
            extra_env.as_ref(),
        )
        .await;
    }

    let mut args: Vec<&str> = vec![
        "-m",
        "pip",
        "install",
        "--upgrade",
        "--disable-pip-version-check",
    ];
    for pkg in packages {
        args.push(pkg.as_str());
    }

    let res = match run_process(
        python_exe,
        &args,
        None,
        Some((log, "pip")),
        extra_env.as_ref(),
    )
    .await
    {
        Ok(r) => r,
        Err(e) => return (false, e),
    };

    if res.success() {
        (true, format!("已安装 {} 个 pip 库", packages.len()))
    } else {
        let src = if res.stderr.trim().is_empty() {
            &res.stdout
        } else {
            &res.stderr
        };
        let last_line = src
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .last()
            .unwrap_or("pip 返回非零退出码");
        (false, format!("{last_line} (ExitCode={})", res.exit_code))
    }
}
