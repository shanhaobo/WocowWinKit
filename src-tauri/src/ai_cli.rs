use crate::log_service::LogService;
use crate::models::{AiCliItemConfig, AiCliStatusResult, InstallStatus, NetworkSettingsConfig};
use crate::process_runner::{find_executable, refresh_process_path, run_process};
use crate::software::build_proxy_env;
use base64::Engine;
use std::path::Path;
use std::time::Duration;

pub fn create_default_ai_cli_tools() -> Vec<AiCliItemConfig> {
    vec![
        AiCliItemConfig {
            id: "antigravity".into(),
            name: "Antigravity CLI (agy)".into(),
            vendor: "Google".into(),
            description: "Google Antigravity 官方终端 AI 编程助手，安装至 %LOCALAPPDATA%\\agy\\bin 并自动加入 PATH。".into(),
            power_shell_install_command: "irm https://antigravity.google/cli/install.ps1 | iex".into(),
            alternative_command: String::new(),
            alternative_label: String::new(),
            detect_command: "agy".into(),
            version_args: "--version".into(),
            docs_url: "https://antigravity.google/docs/cli/reference".into(),
            is_selected: true,
        },
        AiCliItemConfig {
            id: "codex".into(),
            name: "OpenAI Codex CLI (codex)".into(),
            vendor: "OpenAI".into(),
            description: "OpenAI 官方终端编码代理，支持原生 PowerShell 脚本安装，也可通过 Node.js npm 全局安装。".into(),
            power_shell_install_command: "irm https://chatgpt.com/codex/install.ps1 | iex".into(),
            alternative_command: "npm install -g @openai/codex".into(),
            alternative_label: "npm 备选".into(),
            detect_command: "codex".into(),
            version_args: "--version".into(),
            docs_url: "https://github.com/openai/codex".into(),
            is_selected: true,
        },
        AiCliItemConfig {
            id: "claude-code".into(),
            name: "Claude Code (claude)".into(),
            vendor: "Anthropic".into(),
            description: "Anthropic 官方终端 AI 编程助手，推荐先安装 Git for Windows，原生脚本无需管理员权限。".into(),
            power_shell_install_command: "irm https://claude.ai/install.ps1 | iex".into(),
            alternative_command: "npm install -g @anthropic-ai/claude-code".into(),
            alternative_label: "npm 备选".into(),
            detect_command: "claude".into(),
            version_args: "--version".into(),
            docs_url: "https://docs.anthropic.com/en/docs/claude-code".into(),
            is_selected: true,
        },
    ]
}

pub fn build_wrapped_script(command: &str, network_cfg: &NetworkSettingsConfig) -> String {
    let mut lines = vec![
        "$ErrorActionPreference = 'Stop'".to_string(),
        "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false)".to_string(),
        "try { [System.Net.ServicePointManager]::SecurityProtocol = [System.Net.ServicePointManager]::SecurityProtocol -bor [System.Net.SecurityProtocolType]::Tls12 } catch {}".to_string(),
    ];

    if network_cfg.enable_proxy && !network_cfg.proxy_url.trim().is_empty() {
        let escaped = network_cfg.proxy_url.trim().replace('\'', "''");
        lines.push(format!("$env:HTTP_PROXY = '{escaped}'"));
        lines.push(format!("$env:HTTPS_PROXY = '{escaped}'"));
        lines.push(format!("$env:ALL_PROXY = '{escaped}'"));
        lines.push(format!(
            "try {{ [System.Net.WebRequest]::DefaultWebProxy = New-Object System.Net.WebProxy('{escaped}') }} catch {{}}"
        ));
    }

    lines.push(command.trim().to_string());
    lines.join("\r\n")
}

pub fn encode_powershell_command(script: &str) -> String {
    let utf16_bytes: Vec<u8> = script
        .encode_utf16()
        .flat_map(|unit| unit.to_le_bytes())
        .collect();
    base64::engine::general_purpose::STANDARD.encode(utf16_bytes)
}

pub fn resolve_powershell_host() -> String {
    find_executable("pwsh")
        .or_else(|| find_executable("powershell"))
        .unwrap_or_else(|| "powershell.exe".to_string())
}

pub async fn detect_one(item: &AiCliItemConfig) -> AiCliStatusResult {
    if item.detect_command.trim().is_empty() {
        return AiCliStatusResult {
            id: item.id.clone(),
            status: InstallStatus::Unknown,
            installed_version: "-".to_string(),
            status_message: "未配置检测命令".to_string(),
        };
    }

    let Some(exe) = find_executable(&item.detect_command) else {
        return AiCliStatusResult {
            id: item.id.clone(),
            status: InstallStatus::NotInstalled,
            installed_version: "-".to_string(),
            status_message: "未安装".to_string(),
        };
    };

    let mut version_text = "已就绪".to_string();
    let low = exe.to_ascii_lowercase();
    let probe_fut = async {
        if low.ends_with(".cmd") || low.ends_with(".bat") {
            let cmdline = format!("\"{exe}\" {}", item.version_args);
            run_process("cmd.exe", &["/c", &cmdline], None, None, None).await
        } else {
            let args: Vec<&str> = item.version_args.split_whitespace().collect();
            run_process(&exe, &args, None, None, None).await
        }
    };

    if let Ok(Ok(res)) = tokio::time::timeout(Duration::from_secs(8), probe_fut).await {
        let raw = if res.stdout.trim().is_empty() {
            res.stderr.as_str()
        } else {
            res.stdout.as_str()
        };
        if res.success() {
            if let Some(first_line) = raw.lines().map(str::trim).find(|l| !l.is_empty()) {
                version_text = if first_line.chars().count() > 40 {
                    let s: String = first_line.chars().take(40).collect();
                    format!("{s}…")
                } else {
                    first_line.to_string()
                };
            }
        }
    }

    AiCliStatusResult {
        id: item.id.clone(),
        status: InstallStatus::Installed,
        installed_version: version_text.clone(),
        status_message: format!("已安装 ({version_text})"),
    }
}

pub async fn detect_all(items: &[AiCliItemConfig]) -> Vec<AiCliStatusResult> {
    refresh_process_path();
    let mut results = Vec::with_capacity(items.len());
    for item in items {
        results.push(detect_one(item).await);
    }
    results
}

pub async fn install_one(
    item: &AiCliItemConfig,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> AiCliStatusResult {
    let command = item.power_shell_install_command.trim();
    if command.is_empty() {
        return AiCliStatusResult {
            id: item.id.clone(),
            status: InstallStatus::Failed,
            installed_version: "-".to_string(),
            status_message: "安装命令为空".to_string(),
        };
    }

    log.emit_status(format!("正在通过 PowerShell 安装 {}...", item.name));
    let ps_host = resolve_powershell_host();
    let script = build_wrapped_script(command, network_cfg);
    let encoded = encode_powershell_command(&script);
    let extra_env = build_proxy_env(network_cfg);

    let host_name = Path::new(&ps_host)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| ps_host.clone());
    log.info(
        "AiCli",
        format!("使用 {host_name} 安装 {}: {command}", item.name),
    );

    let src = format!("AiCli/{}", item.id);
    match run_process(
        &ps_host,
        &[
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ],
        None,
        Some((log, &src)),
        extra_env.as_ref(),
    )
    .await
    {
        Ok(res) if res.success() => {
            refresh_process_path();
            let mut st = detect_one(item).await;
            if st.status != InstallStatus::Installed {
                st.status = InstallStatus::Installed;
                st.status_message = "命令执行成功（重开终端后生效）".to_string();
            }
            log.success("AiCli", format!("{} 安装完成。", item.name));
            st
        }
        Ok(res) => {
            let err_src = if res.stderr.trim().is_empty() {
                &res.stdout
            } else {
                &res.stderr
            };
            let msg = err_src
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .last()
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("PowerShell 返回退出码 {}", res.exit_code));
            log.error(
                "AiCli",
                format!("{} 安装失败 (ExitCode={}): {msg}", item.name, res.exit_code),
            );
            AiCliStatusResult {
                id: item.id.clone(),
                status: InstallStatus::Failed,
                installed_version: "-".to_string(),
                status_message: msg,
            }
        }
        Err(e) => {
            log.error("AiCli", format!("{} 安装异常: {e}", item.name));
            AiCliStatusResult {
                id: item.id.clone(),
                status: InstallStatus::Failed,
                installed_version: "-".to_string(),
                status_message: e,
            }
        }
    }
}

pub fn open_in_external_powershell(
    item: &AiCliItemConfig,
    network_cfg: &NetworkSettingsConfig,
    log: &LogService,
) -> Result<(), String> {
    let command = item.power_shell_install_command.trim();
    if command.is_empty() {
        return Err("安装命令为空，无法在 PowerShell 中打开。".into());
    }

    let ps_host = resolve_powershell_host();
    let script = build_wrapped_script(command, network_cfg);
    let encoded = encode_powershell_command(&script);

    std::process::Command::new("cmd.exe")
        .args([
            "/c",
            "start",
            "",
            &ps_host,
            "-NoExit",
            "-ExecutionPolicy",
            "Bypass",
            "-EncodedCommand",
            &encoded,
        ])
        .spawn()
        .map_err(|e| format!("打开 PowerShell 窗口失败: {e}"))?;

    log.info(
        "AiCli",
        format!("已在新 PowerShell 窗口启动 {} 安装命令。", item.name),
    );
    Ok(())
}
