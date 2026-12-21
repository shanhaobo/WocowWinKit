use crate::ai_cli::create_default_ai_cli_tools;
use crate::models::{
    AppConfig, SoftwareGroup, SoftwareInstallSource, SoftwareItemConfig, CURRENT_SCHEMA_VERSION,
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

            let defaults = Self::create_default_software_catalog();

            if cfg.schema_version < 2 {
                Self::append_if_missing(&mut cfg.software_catalog, &defaults, "gh");
            }

            if cfg.schema_version < 3 {
                // Reassign built-in developer tools from legacy flat list into the Dev group
                for item in cfg.software_catalog.iter_mut() {
                    if matches!(item.id.as_str(), "git" | "gh" | "nodejs") {
                        item.group = SoftwareGroup::Dev;
                    }
                    if item.id == "nodejs" && item.category == "运行时" {
                        item.category = "前端 / Tauri v2".to_string();
                    }
                }

                for new_id in ["rustup", "msvc-buildtools", "webview2", "dotnet10"] {
                    Self::append_if_missing(&mut cfg.software_catalog, &defaults, new_id);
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

    fn append_if_missing(
        catalog: &mut Vec<SoftwareItemConfig>,
        defaults: &[SoftwareItemConfig],
        id: &str,
    ) {
        let Some(candidate) = defaults.iter().find(|d| d.id == id) else {
            return;
        };
        let exists = catalog.iter().any(|s| {
            s.id.eq_ignore_ascii_case(&candidate.id)
                || (!candidate.winget_id.is_empty()
                    && s.winget_id.eq_ignore_ascii_case(&candidate.winget_id))
        });
        if !exists {
            catalog.push(candidate.clone());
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
            // ===== 通用软件 (General) =====
            SoftwareItemConfig {
                id: "pwsh7".into(),
                name: "PowerShell 7 (最新稳定版)".into(),
                group: SoftwareGroup::General,
                category: "核心基础".into(),
                description: "现代跨平台 PowerShell 7，自动安装/更新至 GitHub 最新稳定版 MSI，保留系统 5.1 不动".into(),
                source: SoftwareInstallSource::PowerShell7Msi,
                winget_id: "Microsoft.PowerShell".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "核心基础".into(),
                description: "微软现代多标签终端，支持 Catppuccin 配色与 Nerd Font".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Microsoft.WindowsTerminal".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "wt".into(),
                is_core_dependency: true,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "zoxide".into(),
                name: "zoxide".into(),
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "智能目录跳转 (cd / cdi)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "ajeetdsouza.zoxide".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "命令行模糊搜索 (Ctrl+R / Ctrl+T / Alt+C)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "junegunn.fzf".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "极速文本搜索工具".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "BurntSushi.ripgrep.MSVC".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "现代化 find 替代工具".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "sharkdp.fd".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "带语法高亮和 Catppuccin 主题的 cat 替代工具".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "sharkdp.bat".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "带图标与 Git 状态的现代 ls 替代工具 (ll/la/lt)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "eza-community.eza".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "高亮分栏 Git Diff 分页器".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "dandavison.delta".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "双行 Catppuccin 提示符引擎（可选预设）".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Starship.Starship".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "默认 rainbow / catppuccin 提示符引擎".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "JanDeDobbeleer.OhMyPosh".into(),
                winget_override_args: String::new(),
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
                group: SoftwareGroup::General,
                category: "终端美化 CLI".into(),
                description: "Catppuccin Mocha 风格系统信息卡 (ff/neofetch)".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Fastfetch-cli.Fastfetch".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "fastfetch".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },

            // ===== 开发软件 (Dev) =====
            SoftwareItemConfig {
                id: "git".into(),
                name: "Git for Windows".into(),
                group: SoftwareGroup::Dev,
                category: "版本控制".into(),
                description: "拉取 wocowterm-settings 仓库与日常开发必备".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Git.Git".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "git".into(),
                is_core_dependency: true,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "gh".into(),
                name: "GitHub CLI (gh)".into(),
                group: SoftwareGroup::Dev,
                category: "版本控制".into(),
                description: "GitHub 官方命令行工具（PR / Issue / Release / Actions / 仓库管理）".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "GitHub.cli".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "gh".into(),
                is_core_dependency: false,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "nodejs".into(),
                name: "Node.js LTS".into(),
                group: SoftwareGroup::Dev,
                category: "前端 / Tauri v2".into(),
                description: "Tauri v2 前端构建、npm 及 claude-hud 所需运行时".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "OpenJS.NodeJS.LTS".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "node".into(),
                is_core_dependency: false,
                is_terminal_dependency: true,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "rustup".into(),
                name: "Rustup (Rust 工具链)".into(),
                group: SoftwareGroup::Dev,
                category: "Tauri v2 开发".into(),
                description: "Rust 官方工具链管理器（含 rustc / cargo），Tauri v2 后端编译必备".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Rustlang.Rustup".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "rustc".into(),
                is_core_dependency: false,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "msvc-buildtools".into(),
                name: "VS 2022 C++ Build Tools (MSVC)".into(),
                group: SoftwareGroup::Dev,
                category: "Tauri v2 开发".into(),
                description: "自动附加 C++ 桌面开发工作负载 (VCTools + Windows SDK)，Rust/Tauri 链接器必备".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Microsoft.VisualStudio.2022.BuildTools".into(),
                winget_override_args: "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended".into(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "vswhere-vc".into(),
                is_core_dependency: false,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "webview2".into(),
                name: "Microsoft Edge WebView2 Runtime".into(),
                group: SoftwareGroup::Dev,
                category: "Tauri v2 运行时".into(),
                description: "Tauri v2 窗口渲染运行时（Win11 默认内置，Win10 缺失时一键补齐）".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Microsoft.EdgeWebView2Runtime".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "webview2-reg".into(),
                is_core_dependency: false,
                is_terminal_dependency: false,
                is_selected: true,
            },
            SoftwareItemConfig {
                id: "dotnet10".into(),
                name: ".NET 10 SDK".into(),
                group: SoftwareGroup::Dev,
                category: "开发 SDK".into(),
                description: "Microsoft .NET 10 开发工具包（C# / WPF / 控制台项目编译与测试）".into(),
                source: SoftwareInstallSource::Winget,
                winget_id: "Microsoft.DotNet.SDK.10".into(),
                winget_override_args: String::new(),
                custom_download_url: String::new(),
                silent_args: "/S".into(),
                detect_command: "dotnet".into(),
                is_core_dependency: false,
                is_terminal_dependency: false,
                is_selected: true,
            },
        ]
    }
}
