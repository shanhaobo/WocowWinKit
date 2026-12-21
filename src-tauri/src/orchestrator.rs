use crate::config_service::ConfigService;
use crate::known_folders;
use crate::log_service::LogService;
use crate::models::{
    AppConfig, EnvironmentHealthReport, FolderStatus, InstallStatus, TerminalStepId,
};
use crate::network;
use crate::process_runner::{find_executable, is_powershell51_in_path, refresh_process_path};
use crate::pwsh_install;
use crate::software;
use crate::terminal_beautify;
use crate::win32_native;
use chrono::Local;

pub async fn run_health_check(
    config: &AppConfig,
    config_service: &ConfigService,
    log: &LogService,
) -> EnvironmentHealthReport {
    refresh_process_path();
    let is_admin = win32_native::is_running_as_administrator();
    let folders = known_folders::inspect_folders(&config.folders.target_parent_directory);
    let folders_total = folders.len();
    let folders_at_target = folders
        .iter()
        .filter(|f| f.status == FolderStatus::AlreadyAtTarget)
        .count();
    let folders_one_drive_count = folders.iter().filter(|f| f.is_one_drive_managed).count();

    let pwsh_info = pwsh_install::detect_installed(log).await;
    let ps51_ok = is_powershell51_in_path();

    let wt_ok = find_executable("wt").is_some()
        || terminal_beautify::find_windows_terminal_settings_path().is_some();
    let git_ok = find_executable("git").is_some();
    let winget_ok = find_executable("winget").is_some();

    let font_ok = win32_native::is_font_registered_in_hklm(&config.terminal.nerd_font_family_check);
    let local_repo =
        terminal_beautify::resolve_local_repo_path(&config.terminal, config_service.base_dir());
    let repo_cloned = local_repo.join(".git").is_dir();
    let preset = terminal_beautify::read_current_prompt_preset();

    let (dns_hijacked, dns_detail) = network::check_github_dns().await;

    EnvironmentHealthReport {
        checked_at: Local::now().format("%H:%M:%S").to_string(),
        is_administrator: is_admin,
        execution_privilege_summary: if is_admin {
            "管理员（不推荐，可能触发 winget 限制）".to_string()
        } else {
            "普通权限（推荐，按需 UAC 提权）".to_string()
        },
        folders_total,
        folders_at_target,
        folders_one_drive_count,
        power_shell7_installed: pwsh_info.is_installed,
        power_shell7_version: pwsh_info.raw_version,
        power_shell51_in_path: ps51_ok,
        windows_terminal_installed: wt_ok,
        git_installed: git_ok,
        winget_available: winget_ok,
        nerd_font_installed_hklm: font_ok,
        repo_cloned,
        current_prompt_preset: preset,
        git_hub_dns_hijacked: dns_hijacked,
        git_hub_dns_detail: dns_detail,
    }
}

pub async fn run_full_pipeline(
    config: &AppConfig,
    terminal_step_ids: &[TerminalStepId],
    config_service: &ConfigService,
    log: &LogService,
) -> Result<String, String> {
    log.info("Pipeline", "========== 开始一键按依赖顺序全自动执行 ==========");

    // Stage 1: Known Folders
    log.emit_status("[阶段 1/5] 正在重定向 Windows 用户目录...");
    let folder_res =
        known_folders::migrate_all(config_service.clone(), log.clone(), config.folders.clone())
            .await?;
    log.info(
        "Pipeline",
        format!(
            "阶段 1 完成: 迁移 {}，跳过 {}，失败 {}",
            folder_res.migrated, folder_res.skipped, folder_res.failed
        ),
    );

    // Stage 2: Core Dependencies
    log.emit_status("[阶段 2/5] 正在安装核心基础依赖 (PowerShell 7 最新版 / WT / Git)...");
    let (mut core_ok, mut core_fail) = (0usize, 0usize);
    for item in config
        .software_catalog
        .iter()
        .filter(|s| s.is_selected && s.is_core_dependency)
    {
        let st = software::install_one(item, &config.network, log).await;
        if st.status == InstallStatus::Installed {
            core_ok += 1;
        } else {
            core_fail += 1;
        }
    }
    log.info(
        "Pipeline",
        format!("阶段 2 完成: 成功 {core_ok}，失败 {core_fail}"),
    );

    // Stage 3: Terminal CLI dependencies
    log.emit_status("[阶段 3/5] 正在安装终端美化 CLI 工具与运行时...");
    let (mut dep_ok, mut dep_fail) = (0usize, 0usize);
    for item in config
        .software_catalog
        .iter()
        .filter(|s| s.is_selected && !s.is_core_dependency && s.is_terminal_dependency)
    {
        let st = software::install_one(item, &config.network, log).await;
        if st.status == InstallStatus::Installed {
            dep_ok += 1;
        } else {
            dep_fail += 1;
        }
    }
    log.info(
        "Pipeline",
        format!("阶段 3 完成: 成功 {dep_ok}，失败 {dep_fail}"),
    );

    // Stage 4: Terminal Beautify
    log.emit_status("[阶段 4/5] 正在执行 wocowterm-settings 终端美化编排...");
    let (mut term_ok, mut term_fail) = (0usize, 0usize);
    for step_id in terminal_step_ids {
        let res = terminal_beautify::execute_step(
            step_id.clone(),
            &config.terminal,
            &config.network,
            config_service,
            log,
        )
        .await;
        if res.success {
            term_ok += 1;
        } else {
            term_fail += 1;
        }
    }
    log.info(
        "Pipeline",
        format!("阶段 4 完成: 成功 {term_ok}，失败 {term_fail}"),
    );

    // Stage 5: Remaining dev tools & custom software
    log.emit_status("[阶段 5/5] 正在安装清单中其余开发工具与自定义软件...");
    let (mut extra_ok, mut extra_fail) = (0usize, 0usize);
    for item in config
        .software_catalog
        .iter()
        .filter(|s| s.is_selected && !s.is_core_dependency && !s.is_terminal_dependency)
    {
        let st = software::install_one(item, &config.network, log).await;
        if st.status == InstallStatus::Installed {
            extra_ok += 1;
        } else {
            extra_fail += 1;
        }
    }
    log.info(
        "Pipeline",
        format!("阶段 5 完成: 成功 {extra_ok}，失败 {extra_fail}"),
    );

    let summary = format!(
        "全流程执行完毕 | 目录: {}迁移/{}跳过/{}失败 | 软件: {}成功/{}失败 | 终端美化: {}成功/{}失败",
        folder_res.migrated,
        folder_res.skipped,
        folder_res.failed,
        core_ok + dep_ok + extra_ok,
        core_fail + dep_fail + extra_fail,
        term_ok,
        term_fail
    );
    log.success("Pipeline", &summary);
    log.emit_status(&summary);
    Ok(summary)
}
