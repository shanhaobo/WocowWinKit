use crate::ai_cli::create_default_ai_cli_tools;
use crate::models::{
    AppConfig, SoftwareInstallSource, SoftwareItemConfig, CURRENT_SCHEMA_VERSION,
};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct ConfigService {
    base_dir: PathBuf,
}

impl ConfigService {
    pub fn new(base_dir: PathBuf) -> Self {
        let backups = base_dir.join("backups");
        let _ = fs::create_dir_all(&backups);
        Self { base_dir }
    }

    pub fn resolve_default_base_dir() -> PathBuf {
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() {
                return parent.to_path_buf();
            }
        }
        std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    }

    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    pub fn config_file_path(&self) -> PathBuf {
        self.base_dir.join("wocow-config.json")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.base_dir.join("backups")
    }

    pub fn load(&self) -> AppConfig {
        let path = self.config_file_path();
        if !path.exists() {
            let defaults = Self::create_default_config();
            let _ = self.save(&defaults);
            return defaults;
        }

        match fs::read_to_string(&path) {
            Ok(raw) => {
                let trimmed = raw.trim_start_matches('\u{feff}');
                match serde_json::from_str::<AppConfig>(trimmed) {
                    Ok(mut cfg) => {
                        Self::ensure_defaults(&mut cfg);
                        cfg
                    }
                    Err(_) => Self::create_default_config(),
                }
            }
            Err(_) => Self::create_default_config(),
        }
    }

    pub fn save(&self, config: &AppConfig) -> Result<(), String> {
        fs::create_dir_all(&self.base_dir).map_err(|e| e.to_string())?;
        let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
        fs::write(self.config_file_path(), json.as_bytes()).map_err(|e| e.to_string())
    }

    pub fn export_to(&self, target_path: &Path, config: &AppConfig) -> Result<(), String> {
        let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
        fs::write(target_path, json.as_bytes()).map_err(|e| e.to_string())
    }

    pub fn import_from(&self, source_path: &Path) -> Result<AppConfig, String> {
        let raw = fs::read_to_string(source_path).map_err(|e| e.to_string())?;
        let trimmed = raw.trim_start_matches('\u{feff}');
        let mut cfg = serde_json::from_str::<AppConfig>(trimmed)
            .map_err(|e| format!("配置文件格式无效: {e}"))?;
        Self::ensure_defaults(&mut cfg);
        self.save(&cfg)?;
        Ok(cfg)
    }

    pub fn ensure_defaults(cfg: &mut AppConfig) {
        if cfg.terminal.local_repo_path.trim().is_empty()
            || cfg
                .terminal
                .local_repo_path
                .eq_ignore_ascii_case(r"%USERPROFILE%\.wocow\wocowterm-settings")
        {
            cfg.terminal.local_repo_path = "wocowterm-settings".to_string();
        }

        if cfg.software_catalog.is_empty() {
            cfg.software_catalog = Self::create_default_software_catalog();
        } else {
            if let Some(pwsh) = cfg.software_catalog.iter_mut().find(|s| s.id == "pwsh7") {
                if pwsh.name.contains("7.6.11") {
                    pwsh.name = "PowerShell 7 (最新稳定版)".to_string();
                }
            }

            if cfg.schema_version < 2 {
                let has_gh = cfg.software_catalog.iter().any(|s| {
                    s.id.eq_ignore_ascii_case("gh") || s.winget_id.eq_ignore_ascii_case("GitHub.cli")
                });
                if !has_gh {
                    if let Some(gh) = Self::create_default_software_catalog()
                        .into_iter()
                        .find(|s| s.id == "gh")
                    {
                        cfg.software_catalog.push(gh);
                    }
                }
            }
        }

        if cfg.ai_cli_tools.is_empty() {
            cfg.ai_cli_tools = create_default_ai_cli_tools();
        }

        if cfg.schema_version < CURRENT_SCHEMA_VERSION {
            cfg.schema_version = CURRENT_SCHEMA_VERSION;
        }
    }

    pub fn create_default_config() -> AppConfig {
        AppConfig {
            schema_version: CURRENT_SCHEMA_VERSION,
            software_catalog: Self::create_default_software_catalog(),
            ai_cli_tools: create_default_ai_cli_tools(),
            ..AppConfig::default()
        }
    }

    pub fn create_default_software_catalog() -> Vec<SoftwareItemConfig> {
        vec![
            SoftwareItemConfig {
                id: "pwsh7".into(),
                name: "PowerShell 7 (最新稳定版)".into(),
                category: "核心基础".into(),
                description: "现代跨平台 PowerShell 7，自动安装/更新至 GitHub 最新稳定版 MSI，保留系统 5.1 不动".into(),
                source: SoftwareInstallSource::PowerShell7Msi,
                winget_id: "Microsoft.PowerShell".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "pwsh".into(),
                is_core_dependency: true,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "wt".into(),
                name: "Windows Terminal".into(),
                category: "核心基础".into(),
                description: "微软现代多标签终端，支持 Catppuccin 配色与 Nerd Font".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Microsoft.WindowsTerminal".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "wt".into(),
                is_core_dependency: true,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "git".into(),
                name: "Git for Windows".into(),
                category: "核心基础".into(),
                description: "拉取 wocowterm-settings 仓库与日常开发必备".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Git.Git".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "git".into(),
                is_core_dependency: true,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "zoxide".into(),
                name: "zoxide".into(),
                category: "终端美化 CLI".into(),
                description: "智能目录跳转 (cd / cdi)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "ajeetdsouza.zoxide".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "zoxide".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "fzf".into(),
                name: "fzf".into(),
                category: "终端美化 CLI".into(),
                description: "命令行模糊搜索 (Ctrl+R / Ctrl+T / Alt+C)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "junegunn.fzf".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "fzf".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "ripgrep".into(),
                name: "ripgrep (rg)".into(),
                category: "终端美化 CLI".into(),
                description: "极速文本搜索工具".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "BurntSushi.ripgrep.MSVC".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "rg".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "fd".into(),
                name: "fd".into(),
                category: "终端美化 CLI".into(),
                description: "现代化 find 替代工具".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "sharkdp.fd".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "fd".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "bat".into(),
                name: "bat".into(),
                category: "终端美化 CLI".into(),
                description: "带语法高亮和 Catppuccin 主题的 cat 替代工具".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "sharkdp.bat".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "bat".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "eza".into(),
                name: "eza".into(),
                category: "终端美化 CLI".into(),
                description: "带图标与 Git 状态的现代 ls 替代工具 (ll/la/lt)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "eza-community.eza".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "eza".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "delta".into(),
                name: "git-delta".into(),
                category: "终端美化 CLI".into(),
                description: "高亮分栏 Git Diff 分页器".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "dandavison.delta".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "delta".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "starship".into(),
                name: "Starship".into(),
                category: "终端美化 CLI".into(),
                description: "双行 Catppuccin 提示符引擎（可选预设）".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Starship.Starship".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "starship".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "ohmyposh".into(),
                name: "Oh My Posh".into(),
                category: "终端美化 CLI".into(),
                description: "默认 rainbow / catppuccin 提示符引擎".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "JanDeDobbeleer.OhMyPosh".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "oh-my-posh".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "fastfetch".into(),
                name: "Fastfetch".into(),
                category: "终端美化 CLI".into(),
                description: "Catppuccin Mocha 风格系统信息卡 (ff/neofetch)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Fastfetch-cli.Fastfetch".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "fastfetch".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "nodejs".into(),
                name: "Node.js LTS".into(),
                category: "运行时".into(),
                description: "wocowterm-settings 及 claude-hud 所需运行时".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "OpenJS.NodeJS.LTS".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "node".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "gh".into(),
                name: "GitHub CLI (gh)".into(),
                category: "开发工具".into(),
                description: "GitHub 官方命令行工具（PR / Issue / Release / Actions / 仓库管理）".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "GitHub.cli".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "gh".into(),
                is_core_dependency: false,
                is_terminal_dependency: false,
                is_selected: true,
            },
        ]
    }
}
