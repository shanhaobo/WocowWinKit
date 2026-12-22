import { invoke } from "@tauri-apps/api/core";
import type {
  AiCliItemConfig,
  AiCliStatusResult,
  AppConfig,
  AppPathsInfo,
  EnvironmentHealthReport,
  FolderMigrateSummary,
  FolderRestoreSummary,
  FolderSettingsConfig,
  FullPipelineResult,
  KnownFolderStatusItem,
  LanguageApplySummary,
  LanguageEnvironmentStatus,
  LanguageSettingsConfig,
  LogEntry,
  NetworkSettingsConfig,
  SoftwareItemConfig,
  SoftwareStatusResult,
  TerminalSettingsConfig,
  TerminalStepId,
  TerminalStepResult,
} from "./types";

export const api = {
  getAppPaths: () => invoke<AppPathsInfo>("get_app_paths"),
  loadConfig: () => invoke<AppConfig>("load_config"),
  saveConfig: (config: AppConfig) => invoke<void>("save_config", { config }),
  exportConfig: (targetPath: string, config: AppConfig) =>
    invoke<void>("export_config", { targetPath, config }),
  importConfig: (sourcePath: string) =>
    invoke<AppConfig>("import_config", { sourcePath }),
  getDefaultAiCliTools: () => invoke<AiCliItemConfig[]>("get_default_ai_cli_tools"),

  runHealthCheck: (config: AppConfig) =>
    invoke<EnvironmentHealthReport>("run_health_check", { config }),
  checkGitHubDns: () => invoke<[boolean, string]>("check_github_dns"),

  inspectFolders: (targetParentDirectory: string) =>
    invoke<KnownFolderStatusItem[]>("inspect_folders", { targetParentDirectory }),
  inspectLanguageStatus: () =>
    invoke<LanguageEnvironmentStatus>("inspect_language_status"),
  applyLanguageSettings: (
    settings: LanguageSettingsConfig,
    network: NetworkSettingsConfig,
  ) => invoke<LanguageApplySummary>("apply_language_settings", { settings, network }),
  restartComputer: () => invoke<void>("restart_computer"),
  migrateFolders: (settings: FolderSettingsConfig) =>
    invoke<FolderMigrateSummary>("migrate_folders", { settings }),
  restoreFoldersSnapshot: (targetParentDirectory: string) =>
    invoke<FolderRestoreSummary>("restore_folders_snapshot", { targetParentDirectory }),
  restoreFoldersDefaults: (skipOneDrive: boolean, targetParentDirectory: string) =>
    invoke<FolderRestoreSummary>("restore_folders_defaults", {
      skipOneDrive,
      targetParentDirectory,
    }),

  detectAllSoftware: (items: SoftwareItemConfig[]) =>
    invoke<SoftwareStatusResult[]>("detect_all_software", { items }),
  installSoftwareItem: (item: SoftwareItemConfig, network: NetworkSettingsConfig) =>
    invoke<SoftwareStatusResult>("install_software_item", { item, network }),

  detectAllAiCli: (items: AiCliItemConfig[]) =>
    invoke<AiCliStatusResult[]>("detect_all_ai_cli", { items }),
  installAiCliItem: (item: AiCliItemConfig, network: NetworkSettingsConfig) =>
    invoke<AiCliStatusResult>("install_ai_cli_item", { item, network }),
  openAiCliInTerminal: (item: AiCliItemConfig, network: NetworkSettingsConfig) =>
    invoke<void>("open_ai_cli_in_terminal", { item, network }),

  runTerminalStep: (
    stepId: TerminalStepId,
    terminal: TerminalSettingsConfig,
    network: NetworkSettingsConfig,
  ) => invoke<TerminalStepResult>("run_terminal_step", { stepId, terminal, network }),

  runFullPipeline: (config: AppConfig, terminalStepIds: TerminalStepId[]) =>
    invoke<FullPipelineResult>("run_full_pipeline", { config, terminalStepIds }),

  getLogs: () => invoke<LogEntry[]>("get_logs"),
  clearLogs: () => invoke<void>("clear_logs"),
  openBackupsFolder: () => invoke<void>("open_backups_folder"),
  openLogsFolder: () => invoke<void>("open_logs_folder"),
};
