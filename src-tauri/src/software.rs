use crate::log_service::LogService;
use crate::models::{
    InstallStatus, NetworkSettingsConfig, SoftwareInstallSource, SoftwareItemConfig,
    SoftwareStatusResult,
};
use crate::network;
use crate::process_runner::{find_executable, refresh_process_path, run_elevated, run_process};
use crate::pwsh_install;
use crate::win32_native;
use std::collections::HashMap;
use std::path::Path;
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
        let mut status = detect_one(item, log).await;
        if status.status != InstallStatus::Installed {
            status.status = InstallStatus::Installed;
            status.status_message = detail.clone();
        }
        log.success("Software", format!("{}: {detail}", item.name));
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
        .join("WocowWinDevSettings")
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
