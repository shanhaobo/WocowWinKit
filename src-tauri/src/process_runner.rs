use crate::log_service::LogService;
use crate::win32_native;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Clone)]
pub struct ProcessResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl ProcessResult {
    pub fn success(&self) -> bool {
        self.exit_code == 0
    }
}

pub fn expand_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '%' {
            if let Some(rel_end) = chars[i + 1..].iter().position(|&c| c == '%') {
                let end = i + 1 + rel_end;
                let var_name: String = chars[i + 1..end].iter().collect();
                if !var_name.is_empty() {
                    if let Ok(val) = std::env::var(&var_name) {
                        out.push_str(&val);
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

pub fn refresh_process_path() {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let machine_path = hklm
        .open_subkey_with_flags(
            r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment",
            KEY_READ,
        )
        .ok()
        .and_then(|k| k.get_raw_value("Path").ok())
        .map(|v| raw_reg_to_string(&v.bytes))
        .unwrap_or_default();

    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let user_path = hkcu
        .open_subkey_with_flags("Environment", KEY_READ)
        .ok()
        .and_then(|k| k.get_raw_value("Path").ok())
        .map(|v| raw_reg_to_string(&v.bytes))
        .unwrap_or_default();

    let mut parts = Vec::new();
    if !machine_path.trim().is_empty() {
        parts.push(expand_env_vars(&machine_path));
    }
    if !user_path.trim().is_empty() {
        parts.push(expand_env_vars(&user_path));
    }

    if !parts.is_empty() {
        let combined = parts.join(";");
        unsafe {
            std::env::set_var("PATH", combined);
        }
    }
}

fn raw_reg_to_string(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes.len() % 2 == 0 {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        let trimmed = match u16s.iter().position(|&v| v == 0) {
            Some(pos) => &u16s[..pos],
            None => &u16s[..],
        };
        String::from_utf16_lossy(trimmed)
    } else {
        String::from_utf8_lossy(bytes)
            .trim_end_matches('\0')
            .to_string()
    }
}

pub fn find_executable(command_name: &str) -> Option<String> {
    let trimmed = command_name.trim();
    if trimmed.is_empty() {
        return None;
    }

    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    let pf86 =
        std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| r"C:\Program Files (x86)".into());
    let local_app = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let app_data = std::env::var("APPDATA").unwrap_or_default();
    let user_profile = std::env::var("USERPROFILE").unwrap_or_default();

    let well_known: Vec<PathBuf> = match trimmed.to_ascii_lowercase().as_str() {
        "pwsh" => vec![
            PathBuf::from(r"C:\Program Files\PowerShell\7\pwsh.exe"),
            Path::new(&pf).join("PowerShell").join("7").join("pwsh.exe"),
        ],
        "git" => vec![
            PathBuf::from(r"C:\Program Files\Git\cmd\git.exe"),
            PathBuf::from(r"C:\Program Files\Git\bin\git.exe"),
        ],
        "gh" => vec![
            PathBuf::from(r"C:\Program Files\GitHub CLI\gh.exe"),
            Path::new(&pf).join("GitHub CLI").join("gh.exe"),
            Path::new(&pf86).join("GitHub CLI").join("gh.exe"),
        ],
        "rustc" => vec![Path::new(&user_profile)
            .join(".cargo")
            .join("bin")
            .join("rustc.exe")],
        "rustup" => vec![Path::new(&user_profile)
            .join(".cargo")
            .join("bin")
            .join("rustup.exe")],
        "cargo" => vec![Path::new(&user_profile)
            .join(".cargo")
            .join("bin")
            .join("cargo.exe")],
        "dotnet" => vec![
            PathBuf::from(r"C:\Program Files\dotnet\dotnet.exe"),
            Path::new(&pf).join("dotnet").join("dotnet.exe"),
            Path::new(&user_profile).join(".dotnet").join("dotnet.exe"),
        ],
        "agy" => vec![
            Path::new(&local_app).join("agy").join("bin").join("agy.exe"),
            Path::new(&user_profile)
                .join(".gemini")
                .join("antigravity-cli")
                .join("bin")
                .join("agy.exe"),
        ],
        "codex" => vec![
            Path::new(&user_profile)
                .join(".codex")
                .join("bin")
                .join("codex.exe"),
            Path::new(&local_app).join("codex").join("codex.exe"),
            Path::new(&app_data).join("npm").join("codex.cmd"),
        ],
        "claude" => vec![
            Path::new(&user_profile)
                .join(".local")
                .join("bin")
                .join("claude.exe"),
            Path::new(&app_data).join("npm").join("claude.cmd"),
        ],
        "wt" => vec![Path::new(&local_app)
            .join("Microsoft")
            .join("WindowsApps")
            .join("wt.exe")],
        "winget" => vec![Path::new(&local_app)
            .join("Microsoft")
            .join("WindowsApps")
            .join("winget.exe")],
        _ => Vec::new(),
    };

    for candidate in well_known {
        if candidate.is_file() {
            return Some(candidate.to_string_lossy().to_string());
        }
    }

    let path_env = std::env::var("PATH").unwrap_or_default();
    let has_ext = Path::new(trimmed).extension().is_some();
    let exts: &[&str] = if has_ext {
        &[""]
    } else {
        &[".exe", ".cmd", ".bat", ".com"]
    };

    for raw_dir in path_env.split(';') {
        let dir = raw_dir.trim().trim_matches('"');
        if dir.is_empty() {
            continue;
        }
        for ext in exts {
            let full = Path::new(dir).join(format!("{trimmed}{ext}"));
            if full.is_file() {
                return Some(full.to_string_lossy().to_string());
            }
        }
    }

    None
}

pub fn is_powershell51_in_path() -> bool {
    find_executable("powershell")
        .map(|p| Path::new(&p).is_file())
        .unwrap_or(false)
}

pub async fn run_process(
    file_name: &str,
    args: &[&str],
    working_dir: Option<&Path>,
    log: Option<(&LogService, &str)>,
    extra_env: Option<&HashMap<String, String>>,
) -> Result<ProcessResult, String> {
    let mut cmd = Command::new(file_name);
    cmd.args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    if let Some(dir) = working_dir {
        cmd.current_dir(dir);
    }
    if let Some(env_map) = extra_env {
        for (k, v) in env_map {
            cmd.env(k, v);
        }
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("启动进程失败 ({file_name}): {e}"))?;

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let log_out = log.map(|(l, s)| (l.clone(), s.to_string()));
    let out_task = tokio::spawn(async move {
        let mut buf = String::new();
        if let Some(pipe) = stdout_pipe {
            let mut reader = BufReader::new(pipe).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if let Some((ref l, ref src)) = log_out {
                    if !line.trim().is_empty() {
                        l.info(src, &line);
                    }
                }
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        buf
    });

    let log_err = log.map(|(l, s)| (l.clone(), s.to_string()));
    let err_task = tokio::spawn(async move {
        let mut buf = String::new();
        if let Some(pipe) = stderr_pipe {
            let mut reader = BufReader::new(pipe).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                if let Some((ref l, ref src)) = log_err {
                    if !line.trim().is_empty() {
                        l.warn(src, &line);
                    }
                }
                buf.push_str(&line);
                buf.push('\n');
            }
        }
        buf
    });

    let status = child
        .wait()
        .await
        .map_err(|e| format!("等待进程退出失败 ({file_name}): {e}"))?;

    let stdout = out_task.await.unwrap_or_default().trim().to_string();
    let stderr = err_task.await.unwrap_or_default().trim().to_string();
    let exit_code = status.code().unwrap_or(-1);

    Ok(ProcessResult {
        exit_code,
        stdout,
        stderr,
    })
}

pub async fn run_elevated(file: String, args: String) -> Result<i32, String> {
    tokio::task::spawn_blocking(move || win32_native::run_elevated_blocking(&file, &args))
        .await
        .map_err(|e| format!("提权任务异常: {e}"))?
}

pub fn open_folder_in_explorer(path: &Path) -> Result<(), String> {
    let _ = std::fs::create_dir_all(path);
    std::process::Command::new("explorer.exe")
        .arg(path)
        .spawn()
        .map_err(|e| format!("打开资源管理器失败: {e}"))?;
    Ok(())
}
