use crate::config_service::ConfigService;
use crate::log_service::LogService;
use crate::models::{
    FolderMigrateSummary, FolderRestoreSummary, FolderSettingsConfig, FolderStatus,
    KnownFolderSnapshot, KnownFolderStatusItem,
};
use crate::process_runner::expand_env_vars;
use crate::win32_native;
use chrono::{Local, Utc};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use windows::core::GUID;

pub struct KnownFolderDef {
    pub key: &'static str,
    pub display_name: &'static str,
    pub sub_folder_name: &'static str,
    pub guid: GUID,
}

pub const ALL_DEFINITIONS: &[KnownFolderDef] = &[
    KnownFolderDef {
        key: "Desktop",
        display_name: "桌面",
        sub_folder_name: "Desktop",
        guid: win32_native::FOLDER_DESKTOP,
    },
    KnownFolderDef {
        key: "Documents",
        display_name: "文档",
        sub_folder_name: "Documents",
        guid: win32_native::FOLDER_DOCUMENTS,
    },
    KnownFolderDef {
        key: "Downloads",
        display_name: "下载",
        sub_folder_name: "Downloads",
        guid: win32_native::FOLDER_DOWNLOADS,
    },
    KnownFolderDef {
        key: "Pictures",
        display_name: "图片",
        sub_folder_name: "Pictures",
        guid: win32_native::FOLDER_PICTURES,
    },
    KnownFolderDef {
        key: "Music",
        display_name: "音乐",
        sub_folder_name: "Music",
        guid: win32_native::FOLDER_MUSIC,
    },
    KnownFolderDef {
        key: "Videos",
        display_name: "视频",
        sub_folder_name: "Videos",
        guid: win32_native::FOLDER_VIDEOS,
    },
    KnownFolderDef {
        key: "Favorites",
        display_name: "收藏夹",
        sub_folder_name: "Favorites",
        guid: win32_native::FOLDER_FAVORITES,
    },
    KnownFolderDef {
        key: "Links",
        display_name: "链接",
        sub_folder_name: "Links",
        guid: win32_native::FOLDER_LINKS,
    },
    KnownFolderDef {
        key: "SavedGames",
        display_name: "保存的游戏",
        sub_folder_name: "Saved Games",
        guid: win32_native::FOLDER_SAVED_GAMES,
    },
    KnownFolderDef {
        key: "Contacts",
        display_name: "联系人",
        sub_folder_name: "Contacts",
        guid: win32_native::FOLDER_CONTACTS,
    },
    KnownFolderDef {
        key: "Searches",
        display_name: "搜索",
        sub_folder_name: "Searches",
        guid: win32_native::FOLDER_SEARCHES,
    },
    KnownFolderDef {
        key: "Objects3D",
        display_name: "3D 对象",
        sub_folder_name: "3D Objects",
        guid: win32_native::FOLDER_OBJECTS_3D,
    },
];

pub fn normalize_path(p: &str) -> String {
    let trimmed = p.trim().replace('/', "\\");
    let without_trailing = trimmed.trim_end_matches('\\');
    if without_trailing.len() == 2 && without_trailing.ends_with(':') {
        format!("{without_trailing}\\")
    } else {
        without_trailing.to_string()
    }
}

pub fn paths_equal(a: &str, b: &str) -> bool {
    normalize_path(a).eq_ignore_ascii_case(&normalize_path(b))
}

pub fn is_sub_path_of(child: &str, parent: &str) -> bool {
    let c = normalize_path(child).to_ascii_lowercase();
    let p = normalize_path(parent).to_ascii_lowercase();
    let prefix = if p.ends_with('\\') { p } else { format!("{p}\\") };
    c.starts_with(&prefix)
}

pub fn is_one_drive_path(path: &str, explicit_roots: Option<&[&str]>) -> bool {
    if path.trim().is_empty() {
        return false;
    }
    let norm = normalize_path(path);
    let norm_low = norm.to_ascii_lowercase();

    let env_roots: Vec<String> = if explicit_roots.is_none() {
        ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"]
            .iter()
            .filter_map(|k| std::env::var(k).ok())
            .filter(|v| !v.trim().is_empty())
            .collect()
    } else {
        Vec::new()
    };

    let check_root = |root: &str| {
        if root.trim().is_empty() {
            return false;
        }
        let r = normalize_path(root).to_ascii_lowercase();
        norm_low == r || norm_low.starts_with(&format!("{r}\\"))
    };

    if let Some(roots) = explicit_roots {
        if roots.iter().any(|r| check_root(r)) {
            return true;
        }
    } else if env_roots.iter().any(|r| check_root(r)) {
        return true;
    }

    norm.split('\\').any(|seg| {
        let s = seg.to_ascii_lowercase();
        s == "onedrive" || s.starts_with("onedrive ") || s.starts_with("onedrive-")
    })
}

pub fn inspect_folders(target_parent_directory: &str) -> Vec<KnownFolderStatusItem> {
    let expanded_parent = expand_env_vars(target_parent_directory).trim().to_string();

    ALL_DEFINITIONS
        .iter()
        .map(|def| {
            let current = win32_native::get_known_folder_path(&def.guid).unwrap_or_default();
            let target = if expanded_parent.is_empty() {
                String::new()
            } else {
                Path::new(&expanded_parent)
                    .join(def.sub_folder_name)
                    .to_string_lossy()
                    .to_string()
            };

            let one_drive = is_one_drive_path(&current, None);
            let (status, msg) = if current.is_empty() {
                (FolderStatus::Failed, "无法读取当前路径".to_string())
            } else if one_drive {
                (
                    FolderStatus::OneDriveSkipped,
                    "OneDrive 托管（将跳过以防同步冲突）".to_string(),
                )
            } else if !target.is_empty() && paths_equal(&current, &target) {
                (FolderStatus::AlreadyAtTarget, "已在目标路径".to_string())
            } else {
                (FolderStatus::NeedsMigration, "待迁移".to_string())
            };

            KnownFolderStatusItem {
                key: def.key.to_string(),
                display_name: def.display_name.to_string(),
                sub_folder_name: def.sub_folder_name.to_string(),
                current_path: current,
                target_path: target,
                is_one_drive_managed: one_drive,
                status,
                status_message: msg,
            }
        })
        .collect()
}

pub fn save_snapshot(
    config_service: &ConfigService,
    log: &LogService,
    reason: &str,
) -> Result<KnownFolderSnapshot, String> {
    let mut folder_paths = HashMap::new();
    for def in ALL_DEFINITIONS {
        if let Some(p) = win32_native::get_known_folder_path(&def.guid) {
            if !p.trim().is_empty() {
                folder_paths.insert(def.key.to_string(), p);
            }
        }
    }

    let snapshot = KnownFolderSnapshot {
        created_at_utc: Utc::now(),
        reason: reason.to_string(),
        folder_paths,
    };

    let backups = config_service.backups_dir();
    fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(&snapshot).map_err(|e| e.to_string())?;

    let stamp = Local::now().format("%Y%m%d-%H%M%S");
    let ts_path = backups.join(format!("folders-snapshot-{stamp}.json"));
    let latest_path = backups.join("folders-snapshot-latest.json");

    fs::write(&ts_path, json.as_bytes()).map_err(|e| e.to_string())?;
    fs::write(&latest_path, json.as_bytes()).map_err(|e| e.to_string())?;
    log.info(
        "KnownFolders",
        format!("已保存目录快照 -> {}", ts_path.display()),
    );
    Ok(snapshot)
}

pub fn load_latest_snapshot(config_service: &ConfigService) -> Option<KnownFolderSnapshot> {
    let latest = config_service
        .backups_dir()
        .join("folders-snapshot-latest.json");
    let raw = fs::read_to_string(latest).ok()?;
    let trimmed = raw.trim_start_matches('\u{feff}');
    serde_json::from_str::<KnownFolderSnapshot>(trimmed).ok()
}

pub fn latest_snapshot_summary(config_service: &ConfigService) -> String {
    match load_latest_snapshot(config_service) {
        Some(snap) => {
            let local_dt = snap.created_at_utc.with_timezone(&Local);
            format!(
                "最新快照: {} ({}，含 {} 项)",
                local_dt.format("%Y-%m-%d %H:%M:%S"),
                snap.reason,
                snap.folder_paths.len()
            )
        }
        None => "尚未生成目录快照".to_string(),
    }
}

pub fn safe_copy_directory(source_dir: &Path, target_dir: &Path) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(target_dir).map_err(|e| e.to_string())?;
    let mut copied_rel = Vec::new();
    let mut stack = vec![(source_dir.to_path_buf(), target_dir.to_path_buf())];

    while let Some((cur_src, cur_dst)) = stack.pop() {
        let _ = fs::create_dir_all(&cur_dst);
        let Ok(entries) = fs::read_dir(&cur_src) else {
            continue;
        };

        for entry in entries.flatten() {
            let src_path = entry.path();
            let file_name = entry.file_name();
            let dst_path = cur_dst.join(&file_name);

            if src_path.is_dir() {
                if win32_native::is_reparse_point(&src_path) {
                    continue;
                }
                stack.push((src_path, dst_path));
            } else if src_path.is_file() {
                if dst_path.exists() {
                    continue;
                }
                if fs::copy(&src_path, &dst_path).is_ok() {
                    if file_name.to_string_lossy().eq_ignore_ascii_case("desktop.ini") {
                        win32_native::copy_file_attributes(&src_path, &dst_path);
                        win32_native::mark_dir_readonly_for_desktop_ini(&cur_dst);
                    }
                    if let Ok(rel) = src_path.strip_prefix(source_dir) {
                        copied_rel.push(rel.to_path_buf());
                    }
                }
            }
        }
    }

    Ok(copied_rel)
}

fn cleanup_copied_files(source_dir: &Path, target_dir: &Path, copied_rel: &[PathBuf]) -> usize {
    let mut removed = 0;
    for rel in copied_rel {
        if rel
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("desktop.ini"))
            .unwrap_or(false)
        {
            continue;
        }
        let src = source_dir.join(rel);
        let dst = target_dir.join(rel);
        if let (Ok(sm), Ok(dm)) = (fs::metadata(&src), fs::metadata(&dst)) {
            if sm.len() == dm.len() && fs::remove_file(&src).is_ok() {
                removed += 1;
            }
        }
    }
    removed
}

pub async fn migrate_all(
    config_service: ConfigService,
    log: LogService,
    settings: FolderSettingsConfig,
) -> Result<FolderMigrateSummary, String> {
    tokio::task::spawn_blocking(move || {
        let parent_dir = expand_env_vars(&settings.target_parent_directory)
            .trim()
            .to_string();
        let parent_path = Path::new(&parent_dir);
        if parent_dir.is_empty() || !parent_path.is_absolute() {
            return Err("请指定有效的绝对路径作为目标父目录（例如 D:\\__Sys_ShellFolders__）。".into());
        }

        if let Some(root) = parent_path.ancestors().last() {
            if !root.exists() {
                return Err(format!("目标磁盘不存在: {}", root.display()));
            }
        }

        fs::create_dir_all(parent_path).map_err(|e| format!("无法创建目标父目录: {e}"))?;
        save_snapshot(&config_service, &log, "BeforeMigration")?;

        let mut migrated = 0usize;
        let mut skipped = 0usize;
        let mut failed = 0usize;

        for def in ALL_DEFINITIONS {
            let current = win32_native::get_known_folder_path(&def.guid).unwrap_or_default();
            let target_buf = parent_path.join(def.sub_folder_name);
            let target = target_buf.to_string_lossy().to_string();

            if current.is_empty() {
                failed += 1;
                continue;
            }

            if is_one_drive_path(&current, None) && settings.skip_one_drive_managed {
                log.warn(
                    "KnownFolders",
                    format!("跳过 [{}]：当前路径在 OneDrive 下 ({current})", def.display_name),
                );
                skipped += 1;
                continue;
            }

            if paths_equal(&current, &target) {
                skipped += 1;
                continue;
            }

            log.emit_status(format!("正在迁移 [{}] -> {target}", def.display_name));
            log.info(
                "KnownFolders",
                format!("开始迁移 [{}]: {current} -> {target}", def.display_name),
            );

            let res: Result<usize, String> = (|| {
                fs::create_dir_all(&target_buf).map_err(|e| e.to_string())?;
                let current_path = Path::new(&current);
                let can_copy = current_path.exists()
                    && !is_sub_path_of(&target, &current)
                    && !is_sub_path_of(&current, &target);

                let copied = if can_copy {
                    let list = safe_copy_directory(current_path, &target_buf)?;
                    log.info(
                        "KnownFolders",
                        format!("[{}] 安全复制完成，共复制 {} 个文件", def.display_name, list.len()),
                    );
                    list
                } else {
                    Vec::new()
                };

                win32_native::set_known_folder_path(&def.guid, &target)?;
                win32_native::notify_shell_changed(Some(&target));

                if settings.cleanup_old_files_after_migration && can_copy && !copied.is_empty() {
                    let removed = cleanup_copied_files(current_path, &target_buf, &copied);
                    log.info(
                        "KnownFolders",
                        format!("[{}] 已按选项清理旧文件 {} 个", def.display_name, removed),
                    );
                }

                Ok(copied.len())
            })();

            match res {
                Ok(_) => {
                    log.success(
                        "KnownFolders",
                        format!("[{}] 已重定向至 {target}", def.display_name),
                    );
                    migrated += 1;
                }
                Err(err) => {
                    log.error(
                        "KnownFolders",
                        format!("[{}] 迁移失败: {err}", def.display_name),
                    );
                    failed += 1;
                }
            }
        }

        win32_native::notify_shell_changed(Some(&parent_dir));
        let folders = inspect_folders(&settings.target_parent_directory);
        let summary = latest_snapshot_summary(&config_service);

        Ok(FolderMigrateSummary {
            migrated,
            skipped,
            failed,
            folders,
            latest_snapshot_summary: summary,
        })
    })
    .await
    .map_err(|e| format!("目录迁移任务异常: {e}"))?
}

pub async fn restore_from_latest_snapshot(
    config_service: ConfigService,
    log: LogService,
    target_parent_directory: String,
) -> Result<FolderRestoreSummary, String> {
    tokio::task::spawn_blocking(move || {
        let snap = load_latest_snapshot(&config_service)
            .ok_or_else(|| "尚未找到历史快照，无法还原。".to_string())?;
        save_snapshot(&config_service, &log, "BeforeRestoreSnapshot")?;
        restore_map(&config_service, &log, &snap.folder_paths, &target_parent_directory)
    })
    .await
    .map_err(|e| format!("快照还原异常: {e}"))?
}

pub async fn restore_to_windows_defaults(
    config_service: ConfigService,
    log: LogService,
    skip_one_drive: bool,
    target_parent_directory: String,
) -> Result<FolderRestoreSummary, String> {
    tokio::task::spawn_blocking(move || {
        save_snapshot(&config_service, &log, "BeforeRestoreDefaults")?;
        let user_profile = std::env::var("USERPROFILE").map_err(|_| "无法获取 USERPROFILE")?;
        let mut map = HashMap::new();
        for def in ALL_DEFINITIONS {
            if let Some(current) = win32_native::get_known_folder_path(&def.guid) {
                if skip_one_drive && is_one_drive_path(&current, None) {
                    log.warn(
                        "KnownFolders",
                        format!("还原默认时跳过 OneDrive 托管目录 [{}]", def.display_name),
                    );
                    continue;
                }
            }
            let default_path = Path::new(&user_profile)
                .join(def.sub_folder_name)
                .to_string_lossy()
                .to_string();
            map.insert(def.key.to_string(), default_path);
        }
        restore_map(&config_service, &log, &map, &target_parent_directory)
    })
    .await
    .map_err(|e| format!("还原默认路径异常: {e}"))?
}

fn restore_map(
    config_service: &ConfigService,
    log: &LogService,
    target_map: &HashMap<String, String>,
    target_parent_directory: &str,
) -> Result<FolderRestoreSummary, String> {
    let mut restored = 0usize;
    let mut failed = 0usize;

    for def in ALL_DEFINITIONS {
        let Some(target) = target_map.get(def.key) else {
            continue;
        };
        if target.trim().is_empty() {
            continue;
        }
        if let Some(current) = win32_native::get_known_folder_path(&def.guid) {
            if paths_equal(&current, target) {
                continue;
            }
        }

        log.emit_status(format!("正在还原 [{}] -> {target}", def.display_name));
        let step: Result<(), String> = (|| {
            fs::create_dir_all(target).map_err(|e| e.to_string())?;
            win32_native::set_known_folder_path(&def.guid, target)?;
            win32_native::notify_shell_changed(Some(target));
            Ok(())
        })();

        match step {
            Ok(_) => {
                log.success(
                    "KnownFolders",
                    format!("已还原 [{}] 指向 -> {target}", def.display_name),
                );
                restored += 1;
            }
            Err(err) => {
                log.error(
                    "KnownFolders",
                    format!("还原 [{}] 失败: {err}", def.display_name),
                );
                failed += 1;
            }
        }
    }

    win32_native::notify_shell_changed(None);
    Ok(FolderRestoreSummary {
        restored,
        failed,
        folders: inspect_folders(target_parent_directory),
        latest_snapshot_summary: latest_snapshot_summary(config_service),
    })
}
