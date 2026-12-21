use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const CURRENT_SCHEMA_VERSION: u32 = 3;
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    #[serde(default)]
    pub folders: FolderSettingsConfig,
    #[serde(default)]
    pub terminal: TerminalSettingsConfig,
    #[serde(default)]
    pub network: NetworkSettingsConfig,
    #[serde(default)]
    pub software_catalog: Vec<SoftwareItemConfig>,
    #[serde(default)]
    pub ai_cli_tools: Vec<AiCliItemConfig>,
}

fn default_schema_version() -> u32 {
    CURRENT_SCHEMA_VERSION
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CURRENT_SCHEMA_VERSION,
            folders: FolderSettingsConfig::default(),
            terminal: TerminalSettingsConfig::default(),
            network: NetworkSettingsConfig::default(),
            software_catalog: Vec::new(),
            ai_cli_tools: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderSettingsConfig {
    #[serde(default = "default_target_parent")]
    pub target_parent_directory: String,
    #[serde(default)]
    pub cleanup_old_files_after_migration: bool,
    #[serde(default = "default_true")]
    pub skip_one_drive_managed: bool,
}

fn default_target_parent() -> String {
    r"D:\__Sys_ShellFolders__".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for FolderSettingsConfig {
    fn default() -> Self {
        Self {
            target_parent_directory: default_target_parent(),
            cleanup_old_files_after_migration: false,
            skip_one_drive_managed: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalSettingsConfig {
    #[serde(default = "default_repo_url")]
    pub repo_url: String,
    #[serde(default = "default_local_repo_path")]
    pub local_repo_path: String,
    #[serde(default = "default_prompt_preset")]
    pub prompt_preset: String,
    #[serde(default = "default_true")]
    pub set_power_shell7_as_wt_default: bool,
    #[serde(default = "default_latest")]
    pub nerd_font_release_tag: String,
    #[serde(default = "default_font_zip")]
    pub nerd_font_zip_name: String,
    #[serde(default = "default_font_check")]
    pub nerd_font_family_check: String,
}

fn default_repo_url() -> String {
    "https://cnb.cool/shanhaobo/wocowterm-settings.git".to_string()
}
fn default_local_repo_path() -> String {
    "wocowterm-settings".to_string()
}
fn default_prompt_preset() -> String {
    "rainbow".to_string()
}
fn default_latest() -> String {
    "latest".to_string()
}
fn default_font_zip() -> String {
    "JetBrainsMono.zip".to_string()
}
fn default_font_check() -> String {
    "JetBrainsMono".to_string()
}

impl Default for TerminalSettingsConfig {
    fn default() -> Self {
        Self {
            repo_url: default_repo_url(),
            local_repo_path: default_local_repo_path(),
            prompt_preset: default_prompt_preset(),
            set_power_shell7_as_wt_default: true,
            nerd_font_release_tag: default_latest(),
            nerd_font_zip_name: default_font_zip(),
            nerd_font_family_check: default_font_check(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkSettingsConfig {
    #[serde(default)]
    pub enable_proxy: bool,
    #[serde(default = "default_proxy_url")]
    pub proxy_url: String,
    #[serde(default)]
    pub git_hub_mirror_prefix: String,
}

fn default_proxy_url() -> String {
    "http://127.0.0.1:7890".to_string()
}

impl Default for NetworkSettingsConfig {
    fn default() -> Self {
        Self {
            enable_proxy: false,
            proxy_url: default_proxy_url(),
            git_hub_mirror_prefix: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoftwareInstallSource {
    PowerShell7Msi,
    Winget,
    CustomUrl,
}

impl Default for SoftwareInstallSource {
    fn default() -> Self {
        Self::Winget
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SoftwareGroup {
    General,
    Dev,
}

impl Default for SoftwareGroup {
    fn default() -> Self {
        Self::General
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareItemConfig {
    #[serde(default = "default_short_id")]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub group: SoftwareGroup,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub source: SoftwareInstallSource,
    #[serde(default)]
    pub winget_id: String,
    #[serde(default)]
    pub winget_override_args: String,
    #[serde(default)]
    pub custom_download_url: String,
    #[serde(default = "default_silent_args")]
    pub silent_args: String,
    #[serde(default)]
    pub detect_command: String,
    #[serde(default)]
    pub is_core_dependency: bool,
    #[serde(default)]
    pub is_terminal_dependency: bool,
    #[serde(default = "default_true")]
    pub is_selected: bool,
}

fn default_short_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()[..8].to_string()
}
fn default_category() -> String {
    "常用工具".to_string()
}
fn default_silent_args() -> String {
    "/S".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCliItemConfig {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub vendor: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub power_shell_install_command: String,
    #[serde(default)]
    pub alternative_command: String,
    #[serde(default)]
    pub alternative_label: String,
    #[serde(default)]
    pub detect_command: String,
    #[serde(default = "default_version_args")]
    pub version_args: String,
    #[serde(default)]
    pub docs_url: String,
    #[serde(default = "default_true")]
    pub is_selected: bool,
}

fn default_version_args() -> String {
    "--version".to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallStatus {
    Unknown,
    Installed,
    UpgradeNeeded,
    NotInstalled,
    Installing,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SoftwareStatusResult {
    pub id: String,
    pub status: InstallStatus,
    pub installed_version: String,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AiCliStatusResult {
    pub id: String,
    pub status: InstallStatus,
    pub installed_version: String,
    pub status_message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FolderStatus {
    NeedsMigration,
    AlreadyAtTarget,
    OneDriveSkipped,
    Migrated,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownFolderStatusItem {
    pub key: String,
    pub display_name: String,
    pub sub_folder_name: String,
    pub current_path: String,
    pub target_path: String,
    pub is_one_drive_managed: bool,
    pub status: FolderStatus,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownFolderSnapshot {
    pub created_at_utc: DateTime<Utc>,
    pub reason: String,
    pub folder_paths: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderMigrateSummary {
    pub migrated: usize,
    pub skipped: usize,
    pub failed: usize,
    pub folders: Vec<KnownFolderStatusItem>,
    pub latest_snapshot_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FolderRestoreSummary {
    pub restored: usize,
    pub failed: usize,
    pub folders: Vec<KnownFolderStatusItem>,
    pub latest_snapshot_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TerminalStepId {
    SyncRepo,
    InstallNerdFontHklm,
    InstallPowerShellModules,
    DeployConfigFiles,
    ConfigureGitDelta,
    ConfigureWindowsTerminal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalStepResult {
    pub id: TerminalStepId,
    pub success: bool,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvironmentHealthReport {
    pub checked_at: String,
    pub is_administrator: bool,
    pub execution_privilege_summary: String,
    pub folders_total: usize,
    pub folders_at_target: usize,
    pub folders_one_drive_count: usize,
    pub power_shell7_installed: bool,
    pub power_shell7_version: String,
    pub power_shell51_in_path: bool,
    pub windows_terminal_installed: bool,
    pub git_installed: bool,
    pub winget_available: bool,
    pub nerd_font_installed_hklm: bool,
    pub repo_cloned: bool,
    pub current_prompt_preset: String,
    pub git_hub_dns_hijacked: bool,
    pub git_hub_dns_detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub source: String,
    pub message: String,
    pub formatted: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppPathsInfo {
    pub app_version: String,
    pub base_dir: String,
    pub config_file_path: String,
    pub backups_dir: String,
    pub logs_dir: String,
    pub latest_snapshot_summary: String,
}
