import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open, save, confirm, message } from "@tauri-apps/plugin-dialog";
import {
  Home,
  FolderKanban,
  Package,
  Code2,
  Bot,
  Terminal,
  Wrench,
  Loader2,
} from "lucide-react";
import { api } from "./api";
import {
  DEFAULT_TERMINAL_STEPS,
  type AiCliItemConfig,
  type AiCliStatusResult,
  type AppConfig,
  type AppPathsInfo,
  type EnvironmentHealthReport,
  type KnownFolderStatusItem,
  type LogEntry,
  type SoftwareGroup,
  type SoftwareItemConfig,
  type SoftwareStatusResult,
  type TerminalStepUiItem,
} from "./types";
import { OverviewPage } from "./pages/OverviewPage";
import { FoldersPage } from "./pages/FoldersPage";
import { SoftwarePage } from "./pages/SoftwarePage";
import { AiCliPage } from "./pages/AiCliPage";
import { TerminalPage } from "./pages/TerminalPage";
import { SettingsLogsPage } from "./pages/SettingsLogsPage";

type PageKey = "overview" | "folders" | "general" | "dev" | "aicli" | "terminal" | "settings";

export default function App() {
  const [activePage, setActivePage] = useState<PageKey>("overview");
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [paths, setPaths] = useState<AppPathsInfo | null>(null);
  const [health, setHealth] = useState<EnvironmentHealthReport | null>(null);
  const [folders, setFolders] = useState<KnownFolderStatusItem[]>([]);
  const [swStatuses, setSwStatuses] = useState<Record<string, SoftwareStatusResult>>({});
  const [aiStatuses, setAiStatuses] = useState<Record<string, AiCliStatusResult>>({});
  const [terminalSteps, setTerminalSteps] = useState<TerminalStepUiItem[]>(DEFAULT_TERMINAL_STEPS);
  const [resolvedRepoPath, setResolvedRepoPath] = useState<string>("");
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [isBusy, setIsBusy] = useState<boolean>(false);
  const [statusBarText, setStatusBarText] = useState<string>("就绪 — 正在初始化环境体检...");

  const initializedRef = useRef(false);

  useEffect(() => {
    const unlistenLog = listen<LogEntry>("log-entry", (event) => {
      setLogs((prev) => {
        const next = [...prev, event.payload];
        return next.length > 2000 ? next.slice(next.length - 2000) : next;
      });
    });

    const unlistenStatus = listen<string>("status-update", (event) => {
      setStatusBarText(event.payload);
    });

    return () => {
      unlistenLog.then((f) => f());
      unlistenStatus.then((f) => f());
    };
  }, []);

  useEffect(() => {
    if (initializedRef.current) return;
    initializedRef.current = true;

    (async () => {
      try {
        const [p, cfg, initialLogs] = await Promise.all([
          api.getAppPaths(),
          api.loadConfig(),
          api.getLogs(),
        ]);
        setPaths(p);
        setConfig(cfg);
        setLogs(initialLogs);

        const repoPath = await api.resolveLocalRepoPath(cfg.terminal);
        setResolvedRepoPath(repoPath);

        const inspected = await api.inspectFolders(cfg.folders.targetParentDirectory);
        setFolders(inspected);

        setStatusBarText("正在执行环境体检...");
        const report = await api.runHealthCheck(cfg);
        setHealth(report);

        setStatusBarText("正在检测软件与 AI CLI 安装状态...");
        const [swList, aiList] = await Promise.all([
          api.detectAllSoftware(cfg.softwareCatalog),
          api.detectAllAiCli(cfg.aiCliTools),
        ]);
        setSwStatuses(Object.fromEntries(swList.map((s) => [s.id, s])));
        setAiStatuses(Object.fromEntries(aiList.map((s) => [s.id, s])));

        const installedSw = swList.filter((s) => s.status === "installed").length;
        const installedAi = aiList.filter((a) => a.status === "installed").length;
        setStatusBarText(
          `就绪 — 体检完成 (${report.checkedAt}) | 软件 ${installedSw}/${swList.length} | AI CLI ${installedAi}/${aiList.length}`,
        );
      } catch (err) {
        setStatusBarText(`初始化失败: ${String(err)}`);
      }
    })();
  }, []);

  useEffect(() => {
    if (!config) return;
    api
      .resolveLocalRepoPath(config.terminal)
      .then(setResolvedRepoPath)
      .catch(() => {});
  }, [config?.terminal.localRepoPath]);

  const runExclusive = async (initialText: string, task: () => Promise<void>) => {
    if (isBusy) {
      await message("当前有任务正在执行，请等待完成。", { title: "提示", kind: "info" });
      return;
    }
    if (config) {
      await api.saveConfig(config).catch(() => {});
    }
    setIsBusy(true);
    setStatusBarText(initialText);
    try {
      await task();
    } catch (err) {
      const msg = String(err);
      setStatusBarText(`执行出错: ${msg}`);
      await message(msg, { title: "执行出错", kind: "error" });
    } finally {
      setIsBusy(false);
    }
  };

  const handleSaveConfig = async (override?: AppConfig) => {
    const target = override ?? config;
    if (!target) return;
    await api.saveConfig(target);
    setStatusBarText(`已保存配置 -> ${paths?.configFilePath ?? "wocow-config.json"}`);
  };

  const handleRefreshHealth = async () => {
    if (!config) return;
    setStatusBarText("正在执行环境体检...");
    const [inspected, report] = await Promise.all([
      api.inspectFolders(config.folders.targetParentDirectory),
      api.runHealthCheck(config),
    ]);
    setFolders(inspected);
    setHealth(report);
    setStatusBarText(`环境体检完成 (${report.checkedAt})`);
  };

  const handleBrowseFolder = async () => {
    if (!config) return;
    const picked = await open({
      directory: true,
      multiple: false,
      title: "选择用户目录统一父目录（例如 D:\\__Sys_ShellFolders__）",
    });
    if (typeof picked === "string" && picked.trim()) {
      const next: AppConfig = {
        ...config,
        folders: { ...config.folders, targetParentDirectory: picked },
      };
      setConfig(next);
      await api.saveConfig(next);
      setFolders(await api.inspectFolders(picked));
    }
  };

  const handleMigrateFolders = async () => {
    if (!config) return;
    const inspected = await api.inspectFolders(config.folders.targetParentDirectory);
    setFolders(inspected);

    const ok = await confirm(
      `即将把所有非 OneDrive 的 Windows 标准用户目录安全迁移至：\n${config.folders.targetParentDirectory}\n\n• 迁移前自动生成快照备份\n• 安全复制旧文件（不覆盖已有文件，保留 desktop.ini）\n• 迁移后清理旧文件：${config.folders.cleanupOldFilesAfterMigration ? "是" : "否（保留原目录）"}\n\n确定继续吗？`,
      { title: "确认迁移用户目录", kind: "info" },
    );
    if (!ok) return;

    await runExclusive("正在迁移用户目录...", async () => {
      const res = await api.migrateFolders(config.folders);
      setFolders(res.folders);
      setPaths((p) => (p ? { ...p, latestSnapshotSummary: res.latestSnapshotSummary } : p));
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(
        `用户目录迁移完成：成功 ${res.migrated}，跳过 ${res.skipped}，失败 ${res.failed}`,
      );
    });
  };

  const handleRestoreSnapshot = async () => {
    if (!config) return;
    const ok = await confirm("确定将用户目录系统指向还原到最新快照？", {
      title: "确认还原快照",
      kind: "warning",
    });
    if (!ok) return;

    await runExclusive("正在从快照还原用户目录...", async () => {
      const res = await api.restoreFoldersSnapshot(config.folders.targetParentDirectory);
      setFolders(res.folders);
      setPaths((p) => (p ? { ...p, latestSnapshotSummary: res.latestSnapshotSummary } : p));
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(`快照还原完成：恢复 ${res.restored} 项，失败 ${res.failed} 项`);
    });
  };

  const handleRestoreDefaults = async () => {
    if (!config) return;
    const ok = await confirm(
      "确定将所有非 OneDrive 的用户目录指向还原为 Windows 默认路径 (%USERPROFILE%\\...)？\n（仅恢复系统目录指向，不会删除目标盘中的文件）",
      { title: "确认还原 Windows 默认路径", kind: "warning" },
    );
    if (!ok) return;

    await runExclusive("正在还原 Windows 默认用户目录...", async () => {
      const res = await api.restoreFoldersDefaults(
        config.folders.skipOneDriveManaged,
        config.folders.targetParentDirectory,
      );
      setFolders(res.folders);
      setPaths((p) => (p ? { ...p, latestSnapshotSummary: res.latestSnapshotSummary } : p));
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(`默认路径还原完成：恢复 ${res.restored} 项，失败 ${res.failed} 项`);
    });
  };

  const handleDetectSoftwareGroup = async (group: SoftwareGroup) => {
    if (!config) return;
    const groupItems = config.softwareCatalog.filter((s) => (s.group ?? "general") === group);
    setStatusBarText(`正在检测${group === "dev" ? "开发" : "通用"}软件安装状态...`);
    const list = await api.detectAllSoftware(groupItems);
    setSwStatuses((prev) => ({ ...prev, ...Object.fromEntries(list.map((s) => [s.id, s])) }));
    const okCount = list.filter((s) => s.status === "installed").length;
    setStatusBarText(`${group === "dev" ? "开发" : "通用"}软件检测完成：${okCount}/${list.length} 已就绪`);
  };

  const handleInstallSingleSoftware = async (item: SoftwareItemConfig) => {
    if (!config) return;
    await runExclusive(`正在安装 ${item.name}...`, async () => {
      setSwStatuses((prev) => ({
        ...prev,
        [item.id]: {
          id: item.id,
          status: "installing",
          installedVersion: "-",
          statusMessage: "安装中...",
        },
      }));
      const res = await api.installSoftwareItem(item, config.network);
      setSwStatuses((prev) => ({ ...prev, [item.id]: res }));
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(
        res.status === "installed" ? `${item.name} 安装完成` : `${item.name} 安装失败，请查看日志`,
      );
    });
  };

  const handleInstallSelectedSoftwareGroup = async (group: SoftwareGroup) => {
    if (!config) return;
    const selected = config.softwareCatalog.filter(
      (s) => (s.group ?? "general") === group && s.isSelected,
    );
    await runExclusive(`正在安装已勾选的${group === "dev" ? "开发" : "通用"}软件...`, async () => {
      let ok = 0;
      let fail = 0;
      for (const item of selected) {
        setSwStatuses((prev) => ({
          ...prev,
          [item.id]: {
            id: item.id,
            status: "installing",
            installedVersion: "-",
            statusMessage: "安装中...",
          },
        }));
        const res = await api.installSoftwareItem(item, config.network);
        setSwStatuses((prev) => ({ ...prev, [item.id]: res }));
        if (res.status === "installed") ok++;
        else fail++;
      }
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(`${group === "dev" ? "开发" : "通用"}软件安装完成：成功 ${ok}，失败 ${fail}`);
    });
  };

  const handleDetectAiCli = async () => {
    if (!config) return;
    setStatusBarText("正在检测 AI 编程 CLI 安装状态...");
    const list = await api.detectAllAiCli(config.aiCliTools);
    setAiStatuses(Object.fromEntries(list.map((a) => [a.id, a])));
    const okCount = list.filter((a) => a.status === "installed").length;
    setStatusBarText(`AI CLI 检测完成：${okCount}/${list.length} 已就绪`);
  };

  const handleInstallSingleAiCli = async (item: AiCliItemConfig) => {
    if (!config) return;
    await runExclusive(`正在通过 PowerShell 安装 ${item.name}...`, async () => {
      setAiStatuses((prev) => ({
        ...prev,
        [item.id]: {
          id: item.id,
          status: "installing",
          installedVersion: "-",
          statusMessage: "正在通过 PowerShell 安装...",
        },
      }));
      const res = await api.installAiCliItem(item, config.network);
      setAiStatuses((prev) => ({ ...prev, [item.id]: res }));
      setStatusBarText(
        res.status === "installed"
          ? `${item.name} 安装完成（重开终端生效）`
          : `${item.name} 安装失败，请查看日志`,
      );
    });
  };

  const handleInstallSelectedAiCli = async () => {
    if (!config) return;
    const selected = config.aiCliTools.filter((t) => t.isSelected);
    await runExclusive("正在通过 PowerShell 安装已勾选 AI CLI...", async () => {
      let ok = 0;
      let fail = 0;
      for (const item of selected) {
        setAiStatuses((prev) => ({
          ...prev,
          [item.id]: {
            id: item.id,
            status: "installing",
            installedVersion: "-",
            statusMessage: "正在通过 PowerShell 安装...",
          },
        }));
        const res = await api.installAiCliItem(item, config.network);
        setAiStatuses((prev) => ({ ...prev, [item.id]: res }));
        if (res.status === "installed") ok++;
        else fail++;
      }
      setStatusBarText(`AI CLI 安装完成：成功 ${ok}，失败 ${fail}（重开终端刷新 PATH）`);
    });
  };

  const handleRunSingleTerminalStep = async (step: TerminalStepUiItem) => {
    if (!config) return;
    await runExclusive(`正在执行: ${step.title}`, async () => {
      setTerminalSteps((prev) =>
        prev.map((s) =>
          s.id === step.id ? { ...s, state: "running", statusMessage: "执行中..." } : s,
        ),
      );
      const res = await api.runTerminalStep(step.id, config.terminal, config.network);
      setTerminalSteps((prev) =>
        prev.map((s) =>
          s.id === step.id
            ? {
                ...s,
                state: res.success ? "completed" : "failed",
                statusMessage: res.message,
              }
            : s,
        ),
      );
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(res.success ? `${step.title} 完成` : `${step.title} 失败，请查看日志`);
    });
  };

  const handleRunSelectedTerminalSteps = async () => {
    if (!config) return;
    const selected = terminalSteps.filter((s) => s.isSelected);
    await runExclusive("正在执行终端美化步骤...", async () => {
      let ok = 0;
      let fail = 0;
      for (const step of selected) {
        setTerminalSteps((prev) =>
          prev.map((s) =>
            s.id === step.id ? { ...s, state: "running", statusMessage: "执行中..." } : s,
          ),
        );
        const res = await api.runTerminalStep(step.id, config.terminal, config.network);
        setTerminalSteps((prev) =>
          prev.map((s) =>
            s.id === step.id
              ? {
                  ...s,
                  state: res.success ? "completed" : "failed",
                  statusMessage: res.message,
                }
              : s,
          ),
        );
        if (res.success) ok++;
        else fail++;
      }
      setHealth(await api.runHealthCheck(config));
      setStatusBarText(
        `终端美化完成：成功 ${ok}，失败 ${fail}（完全关闭并重开 Windows Terminal 生效）`,
      );
    });
  };

  const handleRunOneClick = async () => {
    if (!config) return;
    const ok = await confirm(
      `即将按严格依赖顺序一键执行全部已选配置：\n1. 用户目录迁移至 ${config.folders.targetParentDirectory}\n2. 安装核心基础 (PowerShell 7 最新稳定版 / WT / Git)\n3. 安装终端美化 CLI 工具与运行时\n4. 拉取 wocowterm-settings 到 ${resolvedRepoPath} 并部署字体/主题/Profile/WT 默认配置（预设: ${config.terminal.promptPreset}）\n5. 安装清单中其余开发工具与自定义软件（含 GitHub CLI 等）\n\n确定开始一键执行吗？`,
      { title: "一键全自动配置确认", kind: "info" },
    );
    if (!ok) return;

    await runExclusive("正在执行一键全自动配置...", async () => {
      const stepIds = terminalSteps.filter((s) => s.isSelected).map((s) => s.id);
      const summary = await api.runFullPipeline(config, stepIds);
      const [inspected, swList, report] = await Promise.all([
        api.inspectFolders(config.folders.targetParentDirectory),
        api.detectAllSoftware(config.softwareCatalog),
        api.runHealthCheck(config),
      ]);
      setFolders(inspected);
      setSwStatuses(Object.fromEntries(swList.map((s) => [s.id, s])));
      setHealth(report);
      setStatusBarText(summary);
      await message(
        `${summary}\n\n提示：请完全关闭所有 Windows Terminal 窗口后重新打开，以刷新 PATH 并体验美化后的 PowerShell 7 终端。`,
        { title: "执行完成", kind: "info" },
      );
    });
  };

  const copyToClipboard = async (text: string, label: string) => {
    try {
      await navigator.clipboard.writeText(text.trim());
      setStatusBarText(`已复制 ${label}`);
    } catch {
      setStatusBarText("复制失败，请手动选中复制");
    }
  };

  const navItems: { key: PageKey; label: string; icon: typeof Home }[] = [
    { key: "overview", label: "概览与一键执行", icon: Home },
    { key: "folders", label: "用户目录重定向", icon: FolderKanban },
    { key: "general", label: "通用软件", icon: Package },
    { key: "dev", label: "开发软件", icon: Code2 },
    { key: "aicli", label: "AI 软件", icon: Bot },
    { key: "terminal", label: "终端美化方案", icon: Terminal },
  ];

  return (
    <div className="flex h-screen flex-col bg-[#11111b] text-[#cdd6f4] select-none">
      {/* Main Body */}
      <div className="flex min-h-0 flex-1 overflow-hidden">
        {/* Sidebar */}
        <aside className="flex w-56 shrink-0 flex-col border-r border-[#313244] bg-[#181825]/95 p-3">
          <div className="mb-4 flex items-center gap-2.5 px-2 pt-1">
            <img
              src="/app-icon.png"
              alt="WocowWinDevSettings"
              className="h-8 w-8 rounded-lg shadow"
            />
            <div className="min-w-0">
              <div className="truncate text-sm font-bold tracking-tight text-[#cdd6f4]">
                WocowWinDev
              </div>
              <div className="text-[11px] font-medium text-[#89b4fa]">
                {paths?.appVersion ?? "v2.1.1"} · Tauri
              </div>
            </div>
          </div>

          <nav className="flex-1 space-y-1">
            {navItems.map((item) => {
              const Icon = item.icon;
              const active = activePage === item.key;
              return (
                <button
                  key={item.key}
                  onClick={() => setActivePage(item.key)}
                  className={`flex w-full items-center gap-2.5 rounded-xl px-3 py-2.5 text-left text-sm font-medium transition ${
                    active
                      ? "bg-[#89b4fa]/15 text-[#89b4fa] shadow-inner"
                      : "text-[#bac2de] hover:bg-[#313244]/60 hover:text-[#cdd6f4]"
                  }`}
                >
                  <Icon className="h-4 w-4 shrink-0" />
                  <span className="truncate">{item.label}</span>
                </button>
              );
            })}
          </nav>

          <div className="mt-2 border-t border-[#313244] pt-2">
            <button
              onClick={() => setActivePage("settings")}
              className={`flex w-full items-center gap-2.5 rounded-xl px-3 py-2.5 text-left text-sm font-medium transition ${
                activePage === "settings"
                  ? "bg-[#89b4fa]/15 text-[#89b4fa]"
                  : "text-[#bac2de] hover:bg-[#313244]/60 hover:text-[#cdd6f4]"
              }`}
            >
              <Wrench className="h-4 w-4 shrink-0" />
              <span className="truncate">网络、配置与日志</span>
            </button>
          </div>
        </aside>

        {/* Page Viewport */}
        <main className="min-w-0 flex-1 overflow-hidden p-5 select-text">
          {!config ? (
            <div className="flex h-full items-center justify-center gap-2 text-sm text-[#9399b2]">
              <Loader2 className="h-5 w-5 animate-spin text-[#89b4fa]" />
              正在加载配置...
            </div>
          ) : (
            <>
              {activePage === "overview" && (
                <OverviewPage
                  config={config}
                  health={health}
                  isBusy={isBusy}
                  onRefreshHealth={handleRefreshHealth}
                  onRunOneClick={handleRunOneClick}
                />
              )}

              {activePage === "folders" && (
                <FoldersPage
                  settings={config.folders}
                  folders={folders}
                  latestSnapshotSummary={paths?.latestSnapshotSummary ?? "尚未生成目录快照"}
                  isBusy={isBusy}
                  onChangeSettings={(next) => setConfig({ ...config, folders: next })}
                  onBrowseFolder={handleBrowseFolder}
                  onInspect={async () => {
                    setFolders(await api.inspectFolders(config.folders.targetParentDirectory));
                    setStatusBarText("已刷新 12 个 Windows 用户目录状态");
                  }}
                  onMigrate={handleMigrateFolders}
                  onRestoreSnapshot={handleRestoreSnapshot}
                  onRestoreDefaults={handleRestoreDefaults}
                />
              )}

              {(activePage === "general" || activePage === "dev") && (
                <SoftwarePage
                  key={activePage}
                  group={activePage}
                  items={config.softwareCatalog.filter(
                    (s) => (s.group ?? "general") === activePage,
                  )}
                  statuses={swStatuses}
                  isBusy={isBusy}
                  onToggleSelect={(id, isSelected) =>
                    setConfig({
                      ...config,
                      softwareCatalog: config.softwareCatalog.map((s) =>
                        s.id === id ? { ...s, isSelected } : s,
                      ),
                    })
                  }
                  onSelectAllInGroup={() => {
                    const next = {
                      ...config,
                      softwareCatalog: config.softwareCatalog.map((s) =>
                        (s.group ?? "general") === activePage
                          ? { ...s, isSelected: true }
                          : s,
                      ),
                    };
                    setConfig(next);
                    handleSaveConfig(next);
                  }}
                  onSelectPresetInGroup={() => {
                    const tauriIds = new Set([
                      "nodejs",
                      "rustup",
                      "msvc-buildtools",
                      "webview2",
                    ]);
                    const next = {
                      ...config,
                      softwareCatalog: config.softwareCatalog.map((s) => {
                        if ((s.group ?? "general") !== activePage) return s;
                        return activePage === "dev"
                          ? { ...s, isSelected: tauriIds.has(s.id) }
                          : { ...s, isSelected: s.isCoreDependency };
                      }),
                    };
                    setConfig(next);
                    handleSaveConfig(next);
                  }}
                  onDetectGroup={() => handleDetectSoftwareGroup(activePage)}
                  onInstallSelectedInGroup={() => handleInstallSelectedSoftwareGroup(activePage)}
                  onInstallSingle={handleInstallSingleSoftware}
                  onAddItem={(item) => {
                    const next = {
                      ...config,
                      softwareCatalog: [...config.softwareCatalog, item],
                    };
                    setConfig(next);
                    handleSaveConfig(next);
                    setStatusBarText(`已添加自定义软件: ${item.name}`);
                  }}
                  onRemoveItem={(id) => {
                    const next = {
                      ...config,
                      softwareCatalog: config.softwareCatalog.filter((s) => s.id !== id),
                    };
                    setConfig(next);
                    handleSaveConfig(next);
                    setStatusBarText("已从软件清单移除");
                  }}
                  onSaveConfig={() => handleSaveConfig()}
                />
              )}

              {activePage === "aicli" && (
                <AiCliPage
                  items={config.aiCliTools}
                  statuses={aiStatuses}
                  isBusy={isBusy}
                  onChangeItem={(id, patch) =>
                    setConfig({
                      ...config,
                      aiCliTools: config.aiCliTools.map((t) =>
                        t.id === id ? { ...t, ...patch } : t,
                      ),
                    })
                  }
                  onDetectAll={handleDetectAiCli}
                  onInstallSelected={handleInstallSelectedAiCli}
                  onInstallSingle={handleInstallSingleAiCli}
                  onOpenInTerminal={async (item) => {
                    try {
                      await api.openAiCliInTerminal(item, config.network);
                      setStatusBarText(`已在新 PowerShell 窗口启动 ${item.name} 安装命令`);
                    } catch (err) {
                      await message(String(err), { title: "打开终端失败", kind: "error" });
                    }
                  }}
                  onCopyText={copyToClipboard}
                  onCopyAll={() => {
                    const selected = config.aiCliTools.filter(
                      (t) => t.isSelected && t.powerShellInstallCommand.trim(),
                    );
                    if (selected.length === 0) return;
                    const block = selected
                      .map((t) => `# ${t.name}\n${t.powerShellInstallCommand.trim()}`)
                      .join("\n\n");
                    copyToClipboard(block, `${selected.length} 条 AI CLI PowerShell 安装命令`);
                  }}
                  onResetDefaults={async () => {
                    const defaults = await api.getDefaultAiCliTools();
                    const next = { ...config, aiCliTools: defaults };
                    setConfig(next);
                    await api.saveConfig(next);
                    const list = await api.detectAllAiCli(defaults);
                    setAiStatuses(Object.fromEntries(list.map((a) => [a.id, a])));
                    setStatusBarText("已恢复 Antigravity / Codex / Claude Code 默认命令");
                  }}
                  onSaveConfig={() => handleSaveConfig()}
                />
              )}

              {activePage === "terminal" && (
                <TerminalPage
                  settings={config.terminal}
                  resolvedRepoPath={resolvedRepoPath}
                  steps={terminalSteps}
                  isBusy={isBusy}
                  onChangeSettings={(next) => setConfig({ ...config, terminal: next })}
                  onToggleStep={(id, isSelected) =>
                    setTerminalSteps((prev) =>
                      prev.map((s) => (s.id === id ? { ...s, isSelected } : s)),
                    )
                  }
                  onRunSelectedSteps={handleRunSelectedTerminalSteps}
                  onRunSingleStep={handleRunSingleTerminalStep}
                  onSaveConfig={() => handleSaveConfig()}
                />
              )}

              {activePage === "settings" && (
                <SettingsLogsPage
                  network={config.network}
                  logs={logs}
                  onChangeNetwork={(next) => setConfig({ ...config, network: next })}
                  onTestDns={async () => {
                    setStatusBarText("正在检测 GitHub DNS 解析...");
                    const [hijacked, detail] = await api.checkGitHubDns();
                    setHealth((h) =>
                      h
                        ? { ...h, gitHubDnsHijacked: hijacked, gitHubDnsDetail: detail }
                        : h,
                    );
                    setStatusBarText(`GitHub DNS: ${detail}`);
                    if (hijacked) {
                      await message(
                        `${detail}\n\n建议检查 C:\\Windows\\System32\\drivers\\etc\\hosts 中的 Steam++/Watt Toolkit 残留记录。`,
                        { title: "GitHub DNS 告警", kind: "warning" },
                      );
                    }
                  }}
                  onSaveConfig={() => handleSaveConfig()}
                  onImportConfig={async () => {
                    const picked = await open({
                      title: "导入 WocowWinDevSettings 配置",
                      filters: [{ name: "JSON 配置文件", extensions: ["json"] }],
                    });
                    if (typeof picked === "string") {
                      const imported = await api.importConfig(picked);
                      setConfig(imported);
                      setFolders(await api.inspectFolders(imported.folders.targetParentDirectory));
                      setHealth(await api.runHealthCheck(imported));
                      const [swList, aiList] = await Promise.all([
                        api.detectAllSoftware(imported.softwareCatalog),
                        api.detectAllAiCli(imported.aiCliTools),
                      ]);
                      setSwStatuses(Object.fromEntries(swList.map((s) => [s.id, s])));
                      setAiStatuses(Object.fromEntries(aiList.map((a) => [a.id, a])));
                      setStatusBarText(`已导入配置 <- ${picked}`);
                    }
                  }}
                  onExportConfig={async () => {
                    const target = await save({
                      title: "导出 WocowWinDevSettings 配置",
                      defaultPath: "wocow-config.json",
                      filters: [{ name: "JSON 配置文件", extensions: ["json"] }],
                    });
                    if (typeof target === "string") {
                      await api.exportConfig(target, config);
                      setStatusBarText(`已导出配置 -> ${target}`);
                    }
                  }}
                  onOpenBackups={() => api.openBackupsFolder()}
                  onOpenLogs={() => api.openLogsFolder()}
                  onCopyLogs={() =>
                    copyToClipboard(
                      logs.map((l) => l.formatted).join("\n"),
                      `${logs.length} 条日志`,
                    )
                  }
                  onClearLogs={async () => {
                    await api.clearLogs();
                    setLogs([]);
                  }}
                />
              )}
            </>
          )}
        </main>
      </div>

      {/* Bottom Status Bar */}
      <footer className="flex h-9 shrink-0 items-center justify-between gap-4 border-t border-[#313244] bg-[#181825] px-4 text-xs">
        <div className="flex min-w-0 items-center gap-2">
          {isBusy && <Loader2 className="h-3.5 w-3.5 shrink-0 animate-spin text-[#89b4fa]" />}
          <span className="truncate text-[#cdd6f4]">{statusBarText}</span>
        </div>
        <span
          className="font-mono-code shrink-0 truncate max-w-[380px] text-[11px] text-[#7f849c]"
          title={paths?.configFilePath}
        >
          配置: {paths?.configFilePath ?? "wocow-config.json"}
        </span>
      </footer>
    </div>
  );
}
