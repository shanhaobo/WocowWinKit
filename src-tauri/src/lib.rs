pub mod ai_cli;
pub mod config_service;
pub mod known_folders;
pub mod language_service;
pub mod log_service;
pub mod models;
pub mod network;
pub mod orchestrator;
pub mod process_runner;
pub mod pwsh_install;
pub mod software;
pub mod terminal_beautify;
pub mod win32_native;

use config_service::ConfigService;
use log_service::LogService;
use models::{
    AiCliItemConfig, AiCliStatusResult, AppConfig, AppPathsInfo, EnvironmentHealthReport,
    FolderMigrateSummary, FolderRestoreSummary, FolderSettingsConfig, FullPipelineResult,
    KnownFolderStatusItem, LanguageApplySummary, LanguageEnvironmentStatus,
    LanguageSettingsConfig, LogEntry, NetworkSettingsConfig, SoftwareItemConfig,
    SoftwareStatusResult, TerminalSettingsConfig, TerminalStepId, TerminalStepResult, APP_VERSION,
};
use std::path::Path;
use tauri::State;

pub struct AppState {
    pub config_service: ConfigService,
    pub log_service: LogService,
}

#[tauri::command]
fn get_app_paths(state: State<'_, AppState>) -> AppPathsInfo {
    AppPathsInfo {
        app_version: format!("v{APP_VERSION}"),
        base_dir: state.config_service.base_dir().to_string_lossy().to_string(),
        config_file_path: state
            .config_service
            .config_file_path()
            .to_string_lossy()
            .to_string(),
        backups_dir: state
            .config_service
            .backups_dir()
            .to_string_lossy()
            .to_string(),
        logs_dir: state
            .log_service
            .log_directory()
            .to_string_lossy()
            .to_string(),
        latest_snapshot_summary: known_folders::latest_snapshot_summary(&state.config_service),
    }
}

#[tauri::command]
fn load_config(state: State<'_, AppState>) -> AppConfig {
    state.config_service.load()
}

#[tauri::command]
fn save_config(state: State<'_, AppState>, config: AppConfig) -> Result<(), String> {
    state.config_service.save(&config)?;
    state.log_service.info(
        "Config",
        format!(
            "配置已保存至 {}",
            state.config_service.config_file_path().display()
        ),
    );
    Ok(())
}

#[tauri::command]
fn export_config(
    state: State<'_, AppState>,
    target_path: String,
    config: AppConfig,
) -> Result<(), String> {
    state
        .config_service
        .export_to(Path::new(&target_path), &config)?;
    state
        .log_service
        .success("Config", format!("配置已导出至 {target_path}"));
    Ok(())
}

#[tauri::command]
fn import_config(state: State<'_, AppState>, source_path: String) -> Result<AppConfig, String> {
    let cfg = state.config_service.import_from(Path::new(&source_path))?;
    state
        .log_service
        .success("Config", format!("已导入配置: {source_path}"));
    Ok(cfg)
}

#[tauri::command]
fn get_default_ai_cli_tools() -> Vec<AiCliItemConfig> {
    ai_cli::create_default_ai_cli_tools()
}

#[tauri::command]
async fn run_health_check(
    state: State<'_, AppState>,
    config: AppConfig,
) -> Result<EnvironmentHealthReport, String> {
    let report =
        orchestrator::run_health_check(&config, &state.config_service, &state.log_service).await;
    state.log_service.info(
        "HealthCheck",
        format!(
            "体检完成：目录 {}/{} 已到位，PS7={}，字体HKLM={}",
            report.folders_at_target,
            report.folders_total,
            report.power_shell7_version,
            report.nerd_font_installed_hklm
        ),
    );
    Ok(report)
}

#[tauri::command]
async fn check_github_dns(state: State<'_, AppState>) -> Result<(bool, String), String> {
    let (hijacked, detail) = network::check_github_dns().await;
    if hijacked {
        state.log_service.warn("Network", &detail);
    } else {
        state
            .log_service
            .success("Network", format!("GitHub DNS 检测: {detail}"));
    }
    Ok((hijacked, detail))
}

#[tauri::command]
fn inspect_folders(target_parent_directory: String) -> Vec<KnownFolderStatusItem> {
    known_folders::inspect_folders(&target_parent_directory)
}

#[tauri::command]
fn inspect_language_status() -> LanguageEnvironmentStatus {
    language_service::inspect_language_status()
}

#[tauri::command]
async fn apply_language_settings(
    state: State<'_, AppState>,
    settings: LanguageSettingsConfig,
    network: NetworkSettingsConfig,
) -> Result<LanguageApplySummary, String> {
    language_service::apply_language_settings(&settings, &network, &state.log_service).await
}

#[tauri::command]
fn restart_computer(state: State<'_, AppState>) -> Result<(), String> {
    language_service::initiate_system_restart(&state.log_service)
}

#[tauri::command]
async fn migrate_folders(
    state: State<'_, AppState>,
    settings: FolderSettingsConfig,
) -> Result<FolderMigrateSummary, String> {
    known_folders::migrate_all(
        state.config_service.clone(),
        state.log_service.clone(),
        settings,
    )
    .await
}

#[tauri::command]
async fn restore_folders_snapshot(
    state: State<'_, AppState>,
    target_parent_directory: String,
) -> Result<FolderRestoreSummary, String> {
    known_folders::restore_from_latest_snapshot(
        state.config_service.clone(),
        state.log_service.clone(),
        target_parent_directory,
    )
    .await
}

#[tauri::command]
async fn restore_folders_defaults(
    state: State<'_, AppState>,
    skip_one_drive: bool,
    target_parent_directory: String,
) -> Result<FolderRestoreSummary, String> {
    known_folders::restore_to_windows_defaults(
        state.config_service.clone(),
        state.log_service.clone(),
        skip_one_drive,
        target_parent_directory,
    )
    .await
}

#[tauri::command]
async fn detect_all_software(
    state: State<'_, AppState>,
    items: Vec<SoftwareItemConfig>,
) -> Result<Vec<SoftwareStatusResult>, String> {
    Ok(software::detect_all(&items, &state.log_service).await)
}

#[tauri::command]
async fn install_software_item(
    state: State<'_, AppState>,
    item: SoftwareItemConfig,
    network: NetworkSettingsConfig,
) -> Result<SoftwareStatusResult, String> {
    Ok(software::install_one(&item, &network, &state.log_service).await)
}

#[tauri::command]
async fn detect_all_ai_cli(items: Vec<AiCliItemConfig>) -> Result<Vec<AiCliStatusResult>, String> {
    Ok(ai_cli::detect_all(&items).await)
}

#[tauri::command]
async fn install_ai_cli_item(
    state: State<'_, AppState>,
    item: AiCliItemConfig,
    network: NetworkSettingsConfig,
) -> Result<AiCliStatusResult, String> {
    Ok(ai_cli::install_one(&item, &network, &state.log_service).await)
}

#[tauri::command]
fn open_ai_cli_in_terminal(
    state: State<'_, AppState>,
    item: AiCliItemConfig,
    network: NetworkSettingsConfig,
) -> Result<(), String> {
    ai_cli::open_in_external_powershell(&item, &network, &state.log_service)
}

#[tauri::command]
async fn run_terminal_step(
    state: State<'_, AppState>,
    step_id: TerminalStepId,
    terminal: TerminalSettingsConfig,
    network: NetworkSettingsConfig,
) -> Result<TerminalStepResult, String> {
    Ok(terminal_beautify::execute_step(
        step_id,
        &terminal,
        &network,
        &state.config_service,
        &state.log_service,
    )
    .await)
}

#[tauri::command]
async fn run_full_pipeline(
    state: State<'_, AppState>,
    config: AppConfig,
    terminal_step_ids: Vec<TerminalStepId>,
) -> Result<FullPipelineResult, String> {
    state.config_service.save(&config)?;
    orchestrator::run_full_pipeline(
        &config,
        &terminal_step_ids,
        &state.config_service,
        &state.log_service,
    )
    .await
}

#[tauri::command]
fn get_logs(state: State<'_, AppState>) -> Vec<LogEntry> {
    state.log_service.get_entries()
}

#[tauri::command]
fn clear_logs(state: State<'_, AppState>) {
    state.log_service.clear();
}

#[tauri::command]
fn open_backups_folder(state: State<'_, AppState>) -> Result<(), String> {
    process_runner::open_folder_in_explorer(&state.config_service.backups_dir())
}

#[tauri::command]
fn open_logs_folder(state: State<'_, AppState>) -> Result<(), String> {
    process_runner::open_folder_in_explorer(state.log_service.log_directory())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let base_dir = ConfigService::resolve_default_base_dir();
    let config_service = ConfigService::new(base_dir.clone());
    let log_service = LogService::new(&base_dir);
    let log_for_setup = log_service.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            config_service,
            log_service,
        })
        .setup(move |app| {
            log_for_setup.set_app_handle(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_app_paths,
            load_config,
            save_config,
            export_config,
            import_config,
            get_default_ai_cli_tools,
            run_health_check,
            check_github_dns,
            inspect_folders,
            inspect_language_status,
            apply_language_settings,
            restart_computer,
            migrate_folders,
            restore_folders_snapshot,
            restore_folders_defaults,
            detect_all_software,
            install_software_item,
            detect_all_ai_cli,
            install_ai_cli_item,
            open_ai_cli_in_terminal,
            run_terminal_step,
            run_full_pipeline,
            get_logs,
            clear_logs,
            open_backups_folder,
            open_logs_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running WocowWinKit");
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine;
    use std::fs;

    #[test]
    fn powershell_latest_comparison_works() {
        assert!(pwsh_install::is_up_to_date(
            pwsh_install::parse_semver("PowerShell 7.7.1"),
            pwsh_install::parse_semver("v7.7.1")
        ));
        assert!(pwsh_install::is_up_to_date(
            pwsh_install::parse_semver("PowerShell 7.8.0"),
            pwsh_install::parse_semver("v7.7.1")
        ));
        assert!(!pwsh_install::is_up_to_date(
            pwsh_install::parse_semver("PowerShell 7.6.11"),
            pwsh_install::parse_semver("v7.7.1")
        ));
        assert!(!pwsh_install::is_up_to_date(
            pwsh_install::parse_semver(""),
            pwsh_install::parse_semver("v7.7.1")
        ));
    }

    #[test]
    fn format_winget_error_translates_hresults() {
        let s1 = software::format_winget_error(-1978335107, "", "");
        assert!(s1.contains("0x8A15007D") && s1.contains("管理员"));
        let s2 = software::format_winget_error(-1978335215, "", "");
        assert!(s2.contains("0x8A150011") && s2.contains("网络下载失败"));
        let s3 = software::format_winget_error(-1978335216, "", "");
        assert!(s3.contains("0x8A150010") && s3.contains("哈希校验"));
        let s4 = software::format_winget_error(-1978335164, "", "");
        assert!(s4.contains("0x8A150044") && s4.contains("软件源"));
    }

    #[test]
    fn rewrite_github_url_handles_mirrors_and_non_github() {
        let msi = "https://github.com/PowerShell/PowerShell/releases/download/v7.7.1/PowerShell-7.7.1-win-x64.msi";
        let expected = format!("https://ghfast.top/{msi}");
        assert_eq!(network::rewrite_github_url(msi, "https://ghfast.top"), expected);
        assert_eq!(network::rewrite_github_url(&expected, "https://ghfast.top/"), expected);

        let cnb = "https://cnb.cool/shanhaobo/wocowterm-settings.git";
        assert_eq!(network::rewrite_github_url(cnb, "https://ghfast.top/"), cnb);
    }

    #[test]
    fn is_one_drive_path_detects_managed_folders() {
        let roots = [r"C:\Users\alice\OneDrive"];
        assert!(known_folders::is_one_drive_path(
            r"C:\Users\alice\OneDrive\Documents",
            Some(&roots)
        ));
        assert!(known_folders::is_one_drive_path(
            r"C:\Users\alice\OneDrive - Contoso\Desktop",
            Some(&roots)
        ));
        assert!(!known_folders::is_one_drive_path(
            r"D:\__Sys_ShellFolders__\Documents",
            Some(&roots)
        ));
    }

    #[test]
    fn safe_copy_directory_preserves_existing_files() {
        let root = std::env::temp_dir().join(format!("wocow-test-{}", uuid::Uuid::new_v4().simple()));
        let src = root.join("src");
        let dst = root.join("dst");
        fs::create_dir_all(src.join("sub")).unwrap();
        fs::create_dir_all(&dst).unwrap();

        fs::write(src.join("conflict.txt"), "OLD").unwrap();
        fs::write(dst.join("conflict.txt"), "EXISTING").unwrap();
        fs::write(src.join("sub").join("hello.txt"), "NEW").unwrap();

        let copied = known_folders::safe_copy_directory(&src, &dst).unwrap();
        assert_eq!(fs::read_to_string(dst.join("conflict.txt")).unwrap(), "EXISTING");
        assert_eq!(fs::read_to_string(dst.join("sub").join("hello.txt")).unwrap(), "NEW");
        assert_eq!(copied.len(), 1);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn merge_wt_settings_is_idempotent() {
        let existing = r#"{
          // comment
          "defaultProfile": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}",
          "profiles": {
            "defaults": {},
            "list": [
              { "guid": "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}", "name": "Windows PowerShell" }
            ]
          },
          "schemes": []
        }"#;
        let defaults = r##"
        // Catppuccin Mocha
        {
          "schemes": [
            { "name": "Catppuccin Mocha", "background": "#1E1E2E", "foreground": "#CDD6F4" }
          ]
        }
        "##;

        let once = terminal_beautify::merge_windows_terminal_settings_json(existing, defaults, true).unwrap();
        let twice = terminal_beautify::merge_windows_terminal_settings_json(&once, defaults, true).unwrap();
        let val: serde_json::Value = serde_json::from_str(&twice).unwrap();
        assert_eq!(val["defaultProfile"], terminal_beautify::POWERSHELL_CORE_PROFILE_GUID);
        assert_eq!(val["profiles"]["defaults"]["font"]["face"], "JetBrainsMono NF");
        assert_eq!(val["schemes"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn config_service_roundtrips_and_migrates_v1_and_ai_cli() {
        let dir = std::env::temp_dir().join(format!("wocow-cfg-{}", uuid::Uuid::new_v4().simple()));
        let svc = ConfigService::new(dir.clone());
        let cfg = svc.load();
        assert!(cfg.software_catalog.iter().any(|s| s.id == "gh" && s.winget_id == "GitHub.cli"));
        assert_eq!(cfg.ai_cli_tools.len(), 3);

        // No UTF-8 BOM
        let raw = fs::read(svc.config_file_path()).unwrap();
        assert!(!(raw.len() >= 3 && raw[0] == 0xEF && raw[1] == 0xBB && raw[2] == 0xBF));

        // Migrate legacy v1 config -> v5 (ignores legacy terminal repo fields, adds gh + Tauri v2 dev tools + Python with pip libs + reassigns dev group)
        let legacy = r#"{
          "schemaVersion": 1,
          "terminal": {
            "repoUrl": "https://cnb.cool/shanhaobo/wocowterm-settings.git",
            "localRepoPath": "wocowterm-settings",
            "promptPreset": "starship"
          },
          "softwareCatalog": [
            { "id": "git", "name": "Git", "wingetId": "Git.Git", "description": "拉取 wocowterm-settings 仓库与日常开发必备" }
          ]
        }"#;
        fs::write(svc.config_file_path(), legacy).unwrap();
        let migrated = svc.load();
        assert_eq!(migrated.schema_version, 8);
        assert!(migrated.pipeline.include_folders);
        assert!(migrated.pipeline.include_language);
        assert!(migrated.pipeline.include_general_software);
        assert!(migrated.pipeline.include_terminal_beautify);
        assert!(migrated.pipeline.include_dev_software);
        assert!(migrated.pipeline.include_ai_cli);
        assert!(migrated.language.install_zh_cn_pack);
        assert!(!migrated.language.install_en_us_pack);
        assert!(!migrated.language.install_ja_jp_pack);
        assert!(migrated.language.add_zh_cn_ime);
        assert!(migrated.language.add_en_us_keyboard);
        assert!(!migrated.language.add_ja_jp_ime);
        assert_eq!(migrated.language.target_system_locale, "zh-CN");
        assert!(migrated.language.target_display_language.is_empty());
        assert!(migrated.language.target_region_preset.is_empty());
        assert_eq!(migrated.terminal.prompt_preset, "starship");
        let git_item = migrated
            .software_catalog
            .iter()
            .find(|s| s.id == "git")
            .unwrap();
        assert_eq!(git_item.group, models::SoftwareGroup::Dev);
        assert!(!git_item.description.contains("wocowterm-settings"));
        assert!(migrated.software_catalog.iter().any(|s| s.id == "gh" && s.group == models::SoftwareGroup::Dev));
        assert!(migrated.software_catalog.iter().any(|s| s.id == "rustup" && s.winget_id == "Rustlang.Rustup" && s.group == models::SoftwareGroup::Dev));
        assert!(migrated.software_catalog.iter().any(|s| s.id == "msvc-buildtools" && !s.winget_override_args.is_empty() && s.group == models::SoftwareGroup::Dev));
        assert!(migrated.software_catalog.iter().any(|s| s.id == "webview2" && s.winget_id == "Microsoft.EdgeWebView2Runtime"));
        assert!(migrated.software_catalog.iter().any(|s| s.id == "dotnet10" && s.winget_id == "Microsoft.DotNet.SDK.10"));
        let py = migrated
            .software_catalog
            .iter()
            .find(|s| s.id == "python")
            .expect("python item should be migrated");
        assert_eq!(py.group, models::SoftwareGroup::Dev);
        assert_eq!(py.winget_id, "Python.Python.3.13");
        for expected_pkg in [
            "numpy",
            "pillow",
            "pandas",
            "scipy",
            "matplotlib",
            "requests",
            "tqdm",
            "pyyaml",
            "openpyxl",
        ] {
            assert!(py.pip_packages.iter().any(|p| p == expected_pkg));
        }
        assert_eq!(migrated.ai_cli_tools.len(), 3);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn python_helpers_parse_versions_tags_and_missing_packages() {
        assert_eq!(
            software::preferred_python_dir_tag("Python.Python.3.13"),
            Some("313".to_string())
        );
        assert_eq!(software::preferred_python_dir_tag("Git.Git"), None);

        assert_eq!(
            software::parse_python_version_output("Python 3.13.17", ""),
            Some("3.13.17".to_string())
        );
        assert_eq!(
            software::parse_python_version_output(
                "Python was not found; run without arguments to install from the Microsoft Store",
                ""
            ),
            None
        );

        assert_eq!(
            software::parse_missing_pip_output("WOCOW_MISSING:"),
            Some(Vec::<String>::new())
        );
        assert_eq!(
            software::parse_missing_pip_output("some log\nWOCOW_MISSING:numpy,pillow,pyyaml\n"),
            Some(vec![
                "numpy".to_string(),
                "pillow".to_string(),
                "pyyaml".to_string()
            ])
        );
    }

    #[test]
    fn ai_cli_wraps_proxy_and_encodes_utf16le() {
        let net = NetworkSettingsConfig {
            enable_proxy: true,
            proxy_url: "http://127.0.0.1:7890".into(),
            git_hub_mirror_prefix: String::new(),
        };
        let script = ai_cli::build_wrapped_script("irm https://claude.ai/install.ps1 | iex", &net);
        assert!(script.contains("$env:HTTPS_PROXY = 'http://127.0.0.1:7890'"));
        assert!(script.contains("DefaultWebProxy"));

        let encoded = ai_cli::encode_powershell_command(&script);
        let decoded_bytes = base64::engine::general_purpose::STANDARD.decode(&encoded).unwrap();
        let u16s: Vec<u16> = decoded_bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(String::from_utf16(&u16s).unwrap(), script);
    }

    #[test]
    fn builtin_wocowterm_assets_are_embedded_and_valid() {
        for (name, content) in [
            (
                "Microsoft.PowerShell_profile.ps1",
                terminal_beautify::BUILTIN_POWERSHELL_PROFILE,
            ),
            (
                "windows-terminal-defaults.jsonc",
                terminal_beautify::BUILTIN_WT_DEFAULTS_JSONC,
            ),
            ("starship.toml", terminal_beautify::BUILTIN_STARSHIP_TOML),
            (
                "catppuccin_mocha.omp.json",
                terminal_beautify::BUILTIN_CATPPUCCIN_OMP_JSON,
            ),
            (
                "powerlevel10k_rainbow.omp.json",
                terminal_beautify::BUILTIN_RAINBOW_OMP_JSON,
            ),
            (
                "fastfetch.jsonc",
                terminal_beautify::BUILTIN_FASTFETCH_JSONC,
            ),
            (
                "Catppuccin Mocha.tmTheme",
                terminal_beautify::BUILTIN_BAT_CATPPUCCIN_TMTHEME,
            ),
            (
                "gitconfig-delta",
                terminal_beautify::BUILTIN_GITCONFIG_DELTA,
            ),
        ] {
            assert!(!content.trim().is_empty(), "{name} should not be empty");
            assert!(
                !content.starts_with('\u{feff}'),
                "{name} should not contain UTF-8 BOM"
            );
        }

        // Verify JSON / JSONC assets parse and WT merge works directly with embedded defaults
        let _: serde_json::Value =
            serde_json::from_str(terminal_beautify::BUILTIN_CATPPUCCIN_OMP_JSON).unwrap();
        let _: serde_json::Value =
            serde_json::from_str(terminal_beautify::BUILTIN_RAINBOW_OMP_JSON).unwrap();
        let cleaned_ff = terminal_beautify::strip_jsonc(terminal_beautify::BUILTIN_FASTFETCH_JSONC);
        let _: serde_json::Value = serde_json::from_str(&cleaned_ff).unwrap();

        let merged = terminal_beautify::merge_windows_terminal_settings_json(
            "{}",
            terminal_beautify::BUILTIN_WT_DEFAULTS_JSONC,
            true,
        )
        .unwrap();
        let val: serde_json::Value = serde_json::from_str(&merged).unwrap();
        assert_eq!(
            val["defaultProfile"],
            terminal_beautify::POWERSHELL_CORE_PROFILE_GUID
        );
        assert_eq!(val["schemes"][0]["name"], "Catppuccin Mocha");
    }

    #[test]
    fn language_helpers_detect_tags_ime_order_and_scripts() {
        assert_eq!(language_service::lcid_hex_to_tag("0804"), "zh-CN");
        assert_eq!(language_service::lcid_hex_to_tag("0409"), "en-US");
        assert_eq!(language_service::lcid_hex_to_tag("0411"), "ja-JP");
        assert!(language_service::is_simplified_chinese_tag("zh-CN"));
        assert!(language_service::is_simplified_chinese_tag("zh-Hans-CN"));
        assert!(!language_service::is_simplified_chinese_tag("zh-TW"));
        assert!(language_service::is_japanese_tag("ja-JP"));

        let (has_zh, en_first) = language_service::evaluate_ime_order(&[
            "en-US".to_string(),
            "zh-Hans-CN".to_string(),
            "ja-JP".to_string(),
        ]);
        assert!(has_zh);
        assert!(en_first);

        let (has_zh2, en_first2) = language_service::evaluate_ime_order(&[
            "zh-CN".to_string(),
            "en-US".to_string(),
        ]);
        assert!(has_zh2);
        assert!(!en_first2);

        let net = NetworkSettingsConfig {
            enable_proxy: true,
            proxy_url: "http://127.0.0.1:7890".into(),
            git_hub_mirror_prefix: String::new(),
        };
        let elev = language_service::build_elevated_language_script(
            &["zh-CN", "ja-JP"],
            Some("zh-CN"),
            None,
            Some("Tokyo Standard Time"),
            &net,
            r"C:\Temp\lang.log",
        );
        assert!(elev.contains("Install-Language -Language 'zh-CN'"));
        assert!(elev.contains("Install-Language -Language 'ja-JP'"));
        assert!(elev.contains("Set-WinSystemLocale -SystemLocale 'zh-CN'"));
        assert!(elev.contains("Set-TimeZone -Id 'Tokyo Standard Time'"));
        assert!(!elev.contains("Set-SystemPreferredUILanguage"));

        let user_keep_en_ui = language_service::build_user_language_script(
            true,
            true,
            true,
            true,
            None,
            "en-US",
            None,
        );
        assert!(user_keep_en_ui.contains("Set-WinUserLanguageList"));
        assert!(user_keep_en_ui.contains("ja-JP"));
        assert!(!user_keep_en_ui.contains("Set-WinUILanguageOverride -Language 'zh-CN'"));

        let user_ja_ui = language_service::build_user_language_script(
            true,
            true,
            true,
            true,
            Some("ja-JP"),
            "en-US",
            Some(("ja-JP", 122)),
        );
        assert!(user_ja_ui.contains("Set-WinUILanguageOverride -Language 'ja-JP'"));
        assert!(user_ja_ui.contains("Set-Culture -CultureInfo 'ja-JP'"));

        let live = language_service::inspect_language_status();
        assert!(!live.edition_id.is_empty());
    }
}
