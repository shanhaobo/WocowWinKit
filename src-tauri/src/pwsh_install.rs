use crate::log_service::LogService;
use crate::models::NetworkSettingsConfig;
use crate::network;
use crate::process_runner::{
    find_executable, is_powershell51_in_path, refresh_process_path, run_elevated, run_process,
};
use crate::software::build_proxy_env;
use crate::win32_native;
use serde_json::Value;

const LATEST_RELEASE_API: &str = "https://api.github.com/repos/PowerShell/PowerShell/releases/latest";

#[derive(Debug, Clone)]
pub struct PowerShellInfo {
    pub is_installed: bool,
    pub version: Option<(u32, u32, u32)>,
    pub raw_version: String,
    pub executable_path: Option<String>,
}

pub fn parse_semver(raw: &str) -> Option<(u32, u32, u32)> {
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            let mut parts = Vec::new();
            let mut cur = start;
            while parts.len() < 3 && cur < bytes.len() {
                let d_start = cur;
                while cur < bytes.len() && bytes[cur].is_ascii_digit() {
                    cur += 1;
                }
                if cur == d_start {
                    break;
                }
                if let Ok(n) = raw[d_start..cur].parse::<u32>() {
                    parts.push(n);
                } else {
                    break;
                }
                if parts.len() < 3 {
                    if cur < bytes.len() && bytes[cur] == b'.' {
                        cur += 1;
                    } else {
                        break;
                    }
                }
            }
            if parts.len() == 3 {
                return Some((parts[0], parts[1], parts[2]));
            }
            i = cur.max(start + 1);
        } else {
            i += 1;
        }
    }
    None
}

pub fn is_up_to_date(installed: Option<(u32, u32, u32)>, latest: Option<(u32, u32, u32)>) -> bool {
    match (installed, latest) {
        (Some(i), Some(l)) => i >= l,
        _ => false,
    }
}

pub async fn detect_installed(log: &LogService) -> PowerShellInfo {
    refresh_process_path();
    let Some(pwsh) = find_executable("pwsh") else {
        return PowerShellInfo {
            is_installed: false,
            version: None,
            raw_version: "未安装".to_string(),
            executable_path: None,
        };
    };

    match run_process(&pwsh, &["--version"], None, None, None).await {
        Ok(res) => {
            let raw = if res.stdout.is_empty() {
                res.stderr
            } else {
                res.stdout
            };
            let parsed = parse_semver(&raw);
            let display = parsed
                .map(|(a, b, c)| format!("{a}.{b}.{c}"))
                .unwrap_or(raw);
            PowerShellInfo {
                is_installed: parsed.is_some(),
                version: parsed,
                raw_version: display,
                executable_path: Some(pwsh),
            }
        }
        Err(e) => {
            log.warn("PowerShell7", format!("检测 pwsh 版本失败: {e}"));
            PowerShellInfo {
                is_installed: false,
                version: None,
                raw_version: "检测失败".to_string(),
                executable_path: Some(pwsh),
            }
        }
    }
}

pub async fn ensure_powershell7_latest(
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> (bool, String) {
    let current = detect_installed(log).await;
    log.info(
        "PowerShell7",
        format!(
            "当前本机 PowerShell 7: {}，正在检查最新稳定版...",
            current.raw_version
        ),
    );
    log.emit_status("正在查询 PowerShell 最新稳定版...");

    let mut handled_by_msi = false;
    match try_install_latest_via_github_msi(&current, network_cfg, log).await {
        Ok((true, _, detail)) => {
            log.success("PowerShell7", &detail);
            verify_ps51_preserved(log);
            return (true, detail);
        }
        Ok((false, ok, _)) => handled_by_msi = ok,
        Err(err) => {
            log.warn(
                "PowerShell7",
                format!("GitHub Releases 最新版安装失败，将尝试 winget 备选: {err}"),
            );
        }
    }

    if !handled_by_msi {
        log.emit_status("正在使用 winget 备选方案安装/更新 PowerShell 7 最新版...");
        install_or_upgrade_via_winget_fallback(network_cfg, log).await;
    }

    refresh_process_path();
    let after = detect_installed(log).await;
    verify_ps51_preserved(log);

    if after.is_installed {
        let msg = format!("PowerShell 7 已就绪（当前版本 {}）", after.raw_version);
        log.success("PowerShell7", &msg);
        (true, msg)
    } else {
        let msg = "未能检测到已安装的 PowerShell 7，请检查网络或手动安装。".to_string();
        log.error("PowerShell7", &msg);
        (false, msg)
    }
}

async fn try_install_latest_via_github_msi(
    current: &PowerShellInfo,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> Result<(bool, bool, String), String> {
    let client = network::create_http_client(network_cfg)?;
    let resp = client
        .get(LATEST_RELEASE_API)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("查询 GitHub Release API 失败: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("GitHub API 返回状态码: {}", resp.status()));
    }

    let root: Value = resp
        .json()
        .await
        .map_err(|e| format!("解析 Release JSON 失败: {e}"))?;

    let tag_name = root
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let latest_ver = parse_semver(&tag_name);

    if is_up_to_date(current.version, latest_ver) {
        let cur_s = current
            .version
            .map(|(a, b, c)| format!("{a}.{b}.{c}"))
            .unwrap_or_else(|| current.raw_version.clone());
        return Ok((true, true, format!("PowerShell {cur_s} 已是最新稳定版 ({tag_name})")));
    }

    let mut msi_url: Option<String> = None;
    let mut msi_name: Option<String> = None;
    if let Some(assets) = root.get("assets").and_then(|a| a.as_array()) {
        for asset in assets {
            let name = asset
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let low = name.to_ascii_lowercase();
            if low.starts_with("powershell-") && low.ends_with("-win-x64.msi") {
                msi_name = Some(name.to_string());
                msi_url = asset
                    .get("browser_download_url")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                break;
            }
        }
    }

    let (Some(msi_url), Some(msi_name)) = (msi_url, msi_name) else {
        return Err("未在 GitHub 最新 Release 中找到 win-x64.msi 安装包。".into());
    };

    let download_url = network::rewrite_github_url(&msi_url, &network_cfg.git_hub_mirror_prefix);
    let temp_dir = std::env::temp_dir().join("WocowWinDevSettings");
    let local_msi = temp_dir.join(&msi_name);

    log.info(
        "PowerShell7",
        format!("发现最新稳定版 {tag_name}，正在下载 {msi_name} ({download_url})..."),
    );
    log.emit_status(format!("正在下载 {msi_name}..."));

    let mut last_pct: i32 = -1;
    let log_ref = log.clone();
    let name_for_cb = msi_name.clone();
    network::download_file(&client, &download_url, &local_msi, move |pct| {
        let bucket = ((pct / 10.0).floor() as i32) * 10;
        if bucket > last_pct {
            last_pct = bucket;
            log_ref.emit_status(format!("正在下载 {name_for_cb}... {bucket}%"));
        }
    })
    .await?;

    log.info(
        "PowerShell7",
        format!("下载完成，正在静默安装 {msi_name}（如弹出 UAC 请允许）..."),
    );
    log.emit_status(format!("正在安装 {msi_name}..."));

    let local_msi_str = local_msi.to_string_lossy().to_string();
    let msi_args = format!(
        "/package \"{local_msi_str}\" /quiet /norestart ADD_EXPLORER_CONTEXT_MENU_OPENPOWERSHELL=1 ADD_FILE_CONTEXT_MENU_RUNPOWERSHELL=1 REGISTER_MANIFEST=1 ADD_PATH=1"
    );

    let exit_code = if win32_native::is_running_as_administrator() {
        run_process(
            "msiexec.exe",
            &[
                "/package",
                &local_msi_str,
                "/quiet",
                "/norestart",
                "ADD_EXPLORER_CONTEXT_MENU_OPENPOWERSHELL=1",
                "ADD_FILE_CONTEXT_MENU_RUNPOWERSHELL=1",
                "REGISTER_MANIFEST=1",
                "ADD_PATH=1",
            ],
            None,
            Some((log, "msiexec")),
            None,
        )
        .await?
        .exit_code
    } else {
        run_elevated("msiexec.exe".to_string(), msi_args).await?
    };

    if exit_code == 0 || exit_code == 3010 {
        log.success("PowerShell7", format!("MSI 安装完成 (ExitCode={exit_code})"));
        Ok((false, true, format!("已安装最新稳定版 {tag_name}")))
    } else {
        log.warn("PowerShell7", format!("msiexec 返回非零状态码: {exit_code}"));
        Ok((false, false, format!("msiexec 退出码 {exit_code}")))
    }
}

async fn install_or_upgrade_via_winget_fallback(
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) {
    let winget = find_executable("winget").unwrap_or_else(|| "winget".to_string());
    let extra_env = build_proxy_env(network_cfg);
    let install_args = [
        "install",
        "--id",
        "Microsoft.PowerShell",
        "--exact",
        "--source",
        "winget",
        "--accept-source-agreements",
        "--accept-package-agreements",
        "--silent",
        "--disable-interactivity",
    ];
    let res = run_process(
        &winget,
        &install_args,
        None,
        Some((log, "winget")),
        extra_env.as_ref(),
    )
    .await;

    if res.map(|r| r.exit_code != 0).unwrap_or(true) {
        let upg_args = [
            "upgrade",
            "--id",
            "Microsoft.PowerShell",
            "--exact",
            "--source",
            "winget",
            "--accept-source-agreements",
            "--accept-package-agreements",
            "--silent",
            "--disable-interactivity",
        ];
        let _ = run_process(
            &winget,
            &upg_args,
            None,
            Some((log, "winget")),
            extra_env.as_ref(),
        )
        .await;
    }
}

fn verify_ps51_preserved(log: &LogService) {
    if is_powershell51_in_path() {
        log.info(
            "PowerShell7",
            "确认系统内置 PowerShell 5.1 (powershell.exe) 仍在 PATH 中正常保留。",
        );
    } else {
        log.warn(
            "PowerShell7",
            "警告：未在 PATH 中检测到 Windows PowerShell 5.1 (C:\\Windows\\System32\\WindowsPowerShell\\v1.0)。",
        );
    }
}
