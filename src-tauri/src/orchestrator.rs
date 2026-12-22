use crate::ai_cli;
use crate::config_service::ConfigService;
use crate::known_folders;
use crate::language_service;
use crate::log_service::LogService;
use crate::models::{
    AppConfig, EnvironmentHealthReport, FolderStatus, FullPipelineResult, InstallStatus,
    SoftwareGroup, TerminalStepId,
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
    _config_service: &ConfigService,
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
    let terminal_configs_deployed = terminal_beautify::are_builtin_configs_deployed();
    let preset = terminal_beautify::read_current_prompt_preset();
    let lang = language_service::inspect_language_status();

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
        terminal_configs_deployed,
        current_prompt_preset: preset,
        zh_cn_pack_installed: lang.zh_cn_pack_installed,
        chinese_ime_ready: lang.chinese_ime_installed,
        non_unicode_zh_cn: lang.non_unicode_is_chinese,
        current_display_language: lang.current_display_language,
        git_hub_dns_hijacked: dns_hijacked,
        git_hub_dns_detail: dns_detail,
    }
}

pub async fn run_full_pipeline(
    config: &AppConfig,
    terminal_step_ids: &[TerminalStepId],
    config_service: &ConfigService,
    log: &LogService,
) -> Result<FullPipelineResult, String> {
    let p = &config.pipeline;
    if !p.include_folders
        && !p.include_language
        && !p.include_general_software
        && !p.include_terminal_beautify
        && !p.include_dev_software
        && !p.include_ai_cli
    {
        return Err("请至少勾选一个要参与一键执行的模块。".to_string());
    }

    log.info("Pipeline", "========== 开始一键按依赖顺序全自动执行 ==========");

    let mut summary_parts: Vec<String> = Vec::new();
    let mut requires_reboot = false;
    let mut requires_signout = false;
    let mut reboot_reasons: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    // Stage 1: Known Folders (must precede $PROFILE resolution)
    if p.include_folders {
        log.emit_status("[阶段 1] 正在重定向 Windows 用户目录...");
        let folder_res =
            known_folders::migrate_all(config_service.clone(), log.clone(), config.folders.clone())
                .await?;
        log.info(
            "Pipeline",
            format!(
                "用户目录重定向完成: 迁移 {}，跳过 {}，失败 {}",
                folder_res.migrated, folder_res.skipped, folder_res.failed
            ),
        );
        summary_parts.push(format!(
            "目录: {}迁移/{}跳过/{}失败",
            folder_res.migrated, folder_res.skipped, folder_res.failed
        ));
    } else {
        log.info("Pipeline", "已按勾选跳过: 用户目录重定向");
    }

    // Stage 2: System Language & Region (no auto-reboot mid-pipeline; skips instantly if already zh-CN)
    if p.include_language {
        let lang_cfg = &config.language;
        let any_lang_sub = lang_cfg.install_zh_cn_pack
            || lang_cfg.install_en_us_pack
            || lang_cfg.install_ja_jp_pack
            || lang_cfg.add_zh_cn_ime
            || lang_cfg.add_en_us_keyboard
            || lang_cfg.add_ja_jp_ime
            || !lang_cfg.target_system_locale.trim().is_empty()
            || !lang_cfg.target_display_language.trim().is_empty()
            || !lang_cfg.target_region_preset.trim().is_empty();

        if any_lang_sub {
            log.emit_status("[阶段 2] 正在检测并配置系统中文语言与区域...");
            match language_service::apply_language_settings(lang_cfg, &config.network, log).await {
                Ok(lang_res) => {
                    if lang_res.requires_reboot {
                        requires_reboot = true;
                    }
                    if lang_res.requires_signout {
                        requires_signout = true;
                    }
                    reboot_reasons.extend(lang_res.pending_signout_or_reboot);
                    warnings.extend(lang_res.warnings);
                    summary_parts.push("语言: 已就绪".to_string());
                }
                Err(err) => {
                    log.error("Pipeline", format!("系统语言与区域阶段出错（继续后续阶段）: {err}"));
                    warnings.push(format!("系统语言阶段出错: {err}"));
                    summary_parts.push("语言: 失败".to_string());
                }
            }
        } else {
            log.info("Pipeline", "系统语言与区域页未勾选子项，跳过。");
        }
    } else {
        log.info("Pipeline", "已按勾选跳过: 系统语言与区域");
    }

    // Stage 3: General Software + Dev Prerequisites (Git / Node.js when Dev Software is checked)
    let (mut gen_ok, mut gen_fail) = (0usize, 0usize);
    if p.include_general_software {
        log.emit_status("[阶段 3] 正在安装通用软件（PowerShell 7 最新版 / WT / 终端 CLI）...");
        // Core general dependencies first (pwsh7, wt), then remaining selected general items
        for item in config
            .software_catalog
            .iter()
            .filter(|s| s.group == SoftwareGroup::General && s.is_selected && s.is_core_dependency)
        {
            let st = software::install_one(item, &config.network, log).await;
            if st.status == InstallStatus::Installed {
                gen_ok += 1;
            } else {
                gen_fail += 1;
            }
        }
        for item in config
            .software_catalog
            .iter()
            .filter(|s| s.group == SoftwareGroup::General && s.is_selected && !s.is_core_dependency)
        {
            let st = software::install_one(item, &config.network, log).await;
            if st.status == InstallStatus::Installed {
                gen_ok += 1;
            } else {
                gen_fail += 1;
            }
        }
        log.info(
            "Pipeline",
            format!("通用软件阶段完成: 成功 {gen_ok}，失败 {gen_fail}"),
        );
        summary_parts.push(format!("通用软件: {gen_ok}成功/{gen_fail}失败"));
    } else {
        log.info("Pipeline", "已按勾选跳过: 通用软件");
    }

    let (mut dev_ok, mut dev_fail) = (0usize, 0usize);
    if p.include_dev_software {
        // Install fast core/terminal dev prerequisites (e.g. Git, Node.js) before Terminal Beautify & AI CLI
        for item in config.software_catalog.iter().filter(|s| {
            s.group == SoftwareGroup::Dev
                && s.is_selected
                && (s.is_core_dependency || s.is_terminal_dependency)
        }) {
            log.emit_status(format!("[前置依赖] 正在安装开发基础软件 {}...", item.name));
            let st = software::install_one(item, &config.network, log).await;
            if st.status == InstallStatus::Installed {
                dev_ok += 1;
            } else {
                dev_fail += 1;
            }
        }
    }

    // Stage 4: Terminal Beautify (built-in wocowterm configs, fonts, modules, git-delta, WT settings)
    if p.include_terminal_beautify {
        log.emit_status("[阶段 4] 正在执行内置终端美化方案编排...");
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
            format!("终端美化阶段完成: 成功 {term_ok}，失败 {term_fail}"),
        );
        summary_parts.push(format!("终端美化: {term_ok}成功/{term_fail}失败"));
    } else {
        log.info("Pipeline", "已按勾选跳过: 终端美化方案");
    }

    // Stage 5: Remaining Dev Software (Rustup, MSVC Build Tools, WebView2, .NET 10, Python 3.13 + pip, gh, custom dev)
    if p.include_dev_software {
        log.emit_status("[阶段 5] 正在安装开发软件与 SDK 工具链...");
        for item in config.software_catalog.iter().filter(|s| {
            s.group == SoftwareGroup::Dev
                && s.is_selected
                && !s.is_core_dependency
                && !s.is_terminal_dependency
        }) {
            let st = software::install_one(item, &config.network, log).await;
            if st.status == InstallStatus::Installed {
                dev_ok += 1;
            } else {
                dev_fail += 1;
            }
        }
        log.info(
            "Pipeline",
            format!("开发软件阶段完成: 成功 {dev_ok}，失败 {dev_fail}"),
        );
        summary_parts.push(format!("开发软件: {dev_ok}成功/{dev_fail}失败"));
    } else {
        log.info("Pipeline", "已按勾选跳过: 开发软件");
    }

    // Stage 6: AI Programming Software (Antigravity CLI, OpenAI Codex CLI, Claude Code)
    if p.include_ai_cli {
        log.emit_status("[阶段 6] 正在检测并安装已选 AI 编程软件...");
        refresh_process_path();
        let (mut ai_ok, mut ai_fail) = (0usize, 0usize);
        for item in config.ai_cli_tools.iter().filter(|a| a.is_selected) {
            let existing = ai_cli::detect_one(item).await;
            if existing.status == InstallStatus::Installed {
                log.info(
                    "AiCli",
                    format!(
                        "检测到 {} 已安装 ({})，跳过重复安装。",
                        item.name, existing.installed_version
                    ),
                );
                ai_ok += 1;
                continue;
            }
            let st = ai_cli::install_one(item, &config.network, log).await;
            if st.status == InstallStatus::Installed {
                ai_ok += 1;
            } else {
                ai_fail += 1;
            }
        }
        log.info(
            "Pipeline",
            format!("AI 软件阶段完成: 成功 {ai_ok}，失败 {ai_fail}"),
        );
        summary_parts.push(format!("AI 软件: {ai_ok}成功/{ai_fail}失败"));
    } else {
        log.info("Pipeline", "已按勾选跳过: AI 软件");
    }

    let summary = format!("全流程执行完毕 | {}", summary_parts.join(" | "));
    log.success("Pipeline", &summary);
    log.emit_status(&summary);
    Ok(FullPipelineResult {
        summary,
        requires_reboot,
        requires_signout,
        reboot_reasons,
        warnings,
    })
}
