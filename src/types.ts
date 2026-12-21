export type SoftwareInstallSource = "PowerShell7Msi" | "Winget" | "CustomUrl";

export type SoftwareGroup = "general" | "dev";

export type InstallStatus =
  | "unknown"
  | "installed"
  | "upgradeNeeded"
  | "notInstalled"
  | "installing"
  | "failed";

export type FolderStatus =
  | "needsMigration"
  | "alreadyAtTarget"
  | "oneDriveSkipped"
  | "migrated"
  | "failed";

export type TerminalStepId =
  | "syncRepo"
  | "installNerdFontHklm"
  | "installPowerShellModules"
  | "deployConfigFiles"
  | "configureGitDelta"
  | "configureWindowsTerminal";

export interface FolderSettingsConfig {
  targetParentDirectory: string;
  cleanupOldFilesAfterMigration: boolean;
  skipOneDriveManaged: boolean;
}

export interface TerminalSettingsConfig {
  repoUrl: string;
  localRepoPath: string;
  promptPreset: string;
  setPowerShell7AsWtDefault: boolean;
  nerdFontReleaseTag: string;
  nerdFontZipName: string;
  nerdFontFamilyCheck: string;
}

export interface NetworkSettingsConfig {
  enableProxy: boolean;
  proxyUrl: string;
  gitHubMirrorPrefix: string;
}

export interface SoftwareItemConfig {
  id: string;
  name: string;
  group: SoftwareGroup;
  category: string;
  description: string;
  source: SoftwareInstallSource;
  wingetId: string;
  wingetOverrideArgs: string;
  customDownloadUrl: string;
  silentArgs: string;
  detectCommand: string;
  isCoreDependency: boolean;
  isTerminalDependency: boolean;
  isSelected: boolean;
}

export interface AiCliItemConfig {
  id: string;
  name: string;
  vendor: string;
  description: string;
  powerShellInstallCommand: string;
  alternativeCommand: string;
  alternativeLabel: string;
  detectCommand: string;
  versionArgs: string;
  docsUrl: string;
  isSelected: boolean;
}

export interface AppConfig {
  schemaVersion: number;
  folders: FolderSettingsConfig;
  terminal: TerminalSettingsConfig;
  network: NetworkSettingsConfig;
  softwareCatalog: SoftwareItemConfig[];
  aiCliTools: AiCliItemConfig[];
}

export interface SoftwareStatusResult {
  id: string;
  status: InstallStatus;
  installedVersion: string;
  statusMessage: string;
}

export interface AiCliStatusResult {
  id: string;
  status: InstallStatus;
  installedVersion: string;
  statusMessage: string;
}

export interface KnownFolderStatusItem {
  key: string;
  displayName: string;
  subFolderName: string;
  currentPath: string;
  targetPath: string;
  isOneDriveManaged: boolean;
  status: FolderStatus;
  statusMessage: string;
}

export interface FolderMigrateSummary {
  migrated: number;
  skipped: number;
  failed: number;
  folders: KnownFolderStatusItem[];
  latestSnapshotSummary: string;
}

export interface FolderRestoreSummary {
  restored: number;
  failed: number;
  folders: KnownFolderStatusItem[];
  latestSnapshotSummary: string;
}

export interface TerminalStepResult {
  id: TerminalStepId;
  success: boolean;
  message: string;
}

export interface TerminalStepUiItem {
  id: TerminalStepId;
  title: string;
  description: string;
  isSelected: boolean;
  state: "pending" | "running" | "completed" | "failed";
  statusMessage: string;
}

export interface EnvironmentHealthReport {
  checkedAt: string;
  isAdministrator: boolean;
  executionPrivilegeSummary: string;
  foldersTotal: number;
  foldersAtTarget: number;
  foldersOneDriveCount: number;
  powerShell7Installed: boolean;
  powerShell7Version: string;
  powerShell51InPath: boolean;
  windowsTerminalInstalled: boolean;
  gitInstalled: boolean;
  wingetAvailable: boolean;
  nerdFontInstalledHklm: boolean;
  repoCloned: boolean;
  currentPromptPreset: string;
  gitHubDnsHijacked: boolean;
  gitHubDnsDetail: string;
}

export interface LogEntry {
  timestamp: string;
  level: string;
  source: string;
  message: string;
  formatted: string;
}

export interface AppPathsInfo {
  appVersion: string;
  baseDir: string;
  configFilePath: string;
  backupsDir: string;
  logsDir: string;
  latestSnapshotSummary: string;
}

export const DEFAULT_TERMINAL_STEPS: TerminalStepUiItem[] = [
  {
    id: "syncRepo",
    title: "1. 同步 wocowterm-settings 仓库",
    description: "动态 clone/pull cnb.cool 仓库到程序 .exe 同级目录，保持与 Sync-WinTerm 兼容",
    isSelected: true,
    state: "pending",
    statusMessage: "待执行",
  },
  {
    id: "installNerdFontHklm",
    title: "2. 安装机器级 Nerd Font (HKLM)",
    description: "从 GitHub Release 下载 JetBrainsMono NF 并按需 UAC 提权写入 C:\\Windows\\Fonts 与 HKLM",
    isSelected: true,
    state: "pending",
    statusMessage: "待执行",
  },
  {
    id: "installPowerShellModules",
    title: "3. 安装 PowerShell 7 模块",
    description: "通过 pwsh.exe 安装 Terminal-Icons 与 PSFzf 模块",
    isSelected: true,
    state: "pending",
    statusMessage: "待执行",
  },
  {
    id: "deployConfigFiles",
    title: "4. 部署终端配置文件与主题",
    description: "通过 pwsh 动态解析 $PROFILE（兼容重定向后的文档目录），部署 starship/omp/fastfetch/bat 与预设开关",
    isSelected: true,
    state: "pending",
    statusMessage: "待执行",
  },
  {
    id: "configureGitDelta",
    title: "5. 配置 Git Delta 分页器",
    description: "将全局 git include.path 指向本地仓库 shared/gitconfig-delta",
    isSelected: true,
    state: "pending",
    statusMessage: "待执行",
  },
  {
    id: "configureWindowsTerminal",
    title: "6. 合并 Windows Terminal 设置",
    description: "UTF-8 无 BOM 合并 Catppuccin Mocha 配色、字体与留白，并将 PowerShell 7 设为默认配置",
    isSelected: true,
    state: "pending",
    statusMessage: "待执行",
  },
];
