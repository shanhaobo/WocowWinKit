import { useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { open, save, confirm, message } from "@tauri-apps/plugin-dialog";
import {
  Home,
  FolderKanban,
  Languages,
  Package,
  Code2,
  Bot,
  Terminal,
  Wrench,
  Loader2,
  Globe,
} from "lucide-react";
import { api } from "./api";
import { I18nProvider, resolveInitialUiLang, tr } from "./i18n";
import {
  DEFAULT_TERMINAL_STEPS,
  type AiCliItemConfig,
  type AiCliStatusResult,
  type AppConfig,
  type AppPathsInfo,
  type EnvironmentHealthReport,
  type KnownFolderStatusItem,
  type LanguageEnvironmentStatus,
  type LogEntry,
  type SoftwareGroup,
  type SoftwareItemConfig,
  type SoftwareStatusResult,
  type TerminalStepUiItem,
  type UiLang,
} from "./types";
import { OverviewPage } from "./pages/OverviewPage";
import { FoldersPage } from "./pages/FoldersPage";
import { LanguagePage } from "./pages/LanguagePage";
import { SoftwarePage } from "./pages/SoftwarePage";
import { AiCliPage } from "./pages/AiCliPage";
import { TerminalPage } from "./pages/TerminalPage";
import { SettingsLogsPage } from "./pages/SettingsLogsPage";

type PageKey =
  | "overview"
  | "folders"
  | "language"
  | "general"
  | "dev"
  | "aicli"
  | "terminal"
  | "settings";

export default function App() {
  const [uiLang, setUiLang] = useState<UiLang>(() => resolveInitialUiLang());
  const [activePage, setActivePage] = useState<PageKey>("overview");
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [paths, setPaths] = useState<AppPathsInfo | null>(null);
  const [health, setHealth] = useState<EnvironmentHealthReport | null>(null);
  const [folders, setFolders] = useState<KnownFolderStatusItem[]>([]);
  const [langStatus, setLangStatus] = useState<LanguageEnvironmentStatus | null>(null);
  const [swStatuses, setSwStatuses] = useState<Record<string, SoftwareStatusResult>>({});
  const [aiStatuses, setAiStatuses] = useState<Record<string, AiCliStatusResult>>({});
  const [terminalSteps, setTerminalSteps] = useState<TerminalStepUiItem[]>(DEFAULT_TERMINAL_STEPS);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [isBusy, setIsBusy] = useState<boolean>(false);
  const [statusBarText, setStatusBarText] = useState<string>(() =>
    tr(
      resolveInitialUiLang(),
      "就绪 — 正在初始化环境体检...",
      "Ready — Initializing environment check...",
      "準備中 — システム環境を診断しています...",
    ),
  );

  const initializedRef = useRef(false);
  const t = (zh: string, en: string, ja: string) => tr(uiLang, zh, en, ja);

  const handleChangeUiLang = (nextLang: UiLang) => {
    setUiLang(nextLang);
    if (config) {
      const updated = { ...config, uiLanguage: nextLang };
      setConfig(updated);
      api.saveConfig(updated).catch(() => {});
    }
  };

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
        const [p, cfg, initialLogs, initialLang] = await Promise.all([
          api.getAppPaths(),
          api.loadConfig(),
          api.getLogs(),
          api.inspectLanguageStatus(),
        ]);
        const resolvedLang = resolveInitialUiLang(cfg.uiLanguage);
        setUiLang(resolvedLang);
        setPaths(p);
        setConfig({ ...cfg, uiLanguage: resolvedLang });
        setLogs(initialLogs);
        setLangStatus(initialLang);

        const inspected = await api.inspectFolders(cfg.folders.targetParentDirectory);
        setFolders(inspected);

        setStatusBarText(
          tr(resolvedLang, "正在执行环境体检...", "Running health check...", "環境診断を実行中..."),
        );
        const report = await api.runHealthCheck(cfg);
        setHealth(report);

        setStatusBarText(
          tr(
            resolvedLang,
            "正在检测软件与 AI CLI 安装状态...",
            "Detecting installed software & AI CLIs...",
            "ソフトウェアと AI ツールの導入状態を検出中...",
          ),
        );
        const [swList, aiList] = await Promise.all([
          api.detectAllSoftware(cfg.softwareCatalog),
          api.detectAllAiCli(cfg.aiCliTools),
        ]);
        setSwStatuses(Object.fromEntries(swList.map((s) => [s.id, s])));
        setAiStatuses(Object.fromEntries(aiList.map((s) => [s.id, s])));

        const installedSw = swList.filter((s) => s.status === "installed").length;
        const installedAi = aiList.filter((a) => a.status === "installed").length;
        setStatusBarText(
          tr(
            resolvedLang,
            `就绪 — 体检完成 (${report.checkedAt}) | 软件 ${installedSw}/${swList.length} | AI CLI ${installedAi}/${aiList.length}`,
            `Ready — Checked (${report.checkedAt}) | Software ${installedSw}/${swList.length} | AI CLI ${installedAi}/${aiList.length}`,
            `準備完了 — 診断済 (${report.checkedAt}) | ソフト ${installedSw}/${swList.length} | AI CLI ${installedAi}/${aiList.length}`,
          ),
        );
      } catch (err) {
        setStatusBarText(`Init failed: ${String(err)}`);
      }
    })();
  }, []);

  const runExclusive = async (initialText: string, task: () => Promise<void>) => {
    if (isBusy) {
      await message(
        t(
          "当前有任务正在执行，请等待完成。",
          "Another task is currently running. Please wait.",
          "現在別のタスクが実行中です。完了までお待ちください。",
        ),
        { title: t("提示", "Notice", "通知"), kind: "info" },
      );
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
      setStatusBarText(t(`执行出错: ${msg}`, `Error: ${msg}`, `エラー: ${msg}`));
      await message(msg, { title: t("执行出错", "Execution Error", "実行エラー"), kind: "error" });
    } finally {
      setIsBusy(false);
    }
  };

  const handleSaveConfig = async (override?: AppConfig) => {
    const target = override ?? config;
    if (!target) return;
    await api.saveConfig(target);
    setStatusBarText(
      `${t("已保存配置", "Saved config", "設定を保存しました")} -> ${paths?.configFilePath ?? "wocow-config.json"}`,
    );
  };

  const handleRefreshHealth = async () => {
    if (!config) return;
    setStatusBarText(t("正在执行环境体检...", "Running health check...", "環境診断を実行中..."));
    const [inspected, report, lang] = await Promise.all([
      api.inspectFolders(config.folders.targetParentDirectory),
      api.runHealthCheck(config),
      api.inspectLanguageStatus(),
    ]);
    setFolders(inspected);
    setHealth(report);
    setLangStatus(lang);
    setStatusBarText(
      t(
        `环境体检完成 (${report.checkedAt})`,
        `Health check complete (${report.checkedAt})`,
        `環境診断が完了しました (${report.checkedAt})`,
      ),
    );
  };

  const handleBrowseFolder = async () => {
    if (!config) return;
    const picked = await open({
      directory: true,
      multiple: false,
      title: t(
        "选择用户目录统一父目录（例如 D:\\__Sys_ShellFolders__）",
        "Select Target Parent Directory (e.g. D:\\__Sys_ShellFolders__)",
        "移行先の親フォルダーを選択 (例: D:\\__Sys_ShellFolders__)",
      ),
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
      t(
        `即将把所有非 OneDrive 的 Windows 标准用户目录安全迁移至：\n${config.folders.targetParentDirectory}\n\n• 迁移前自动生成快照备份\n• 安全复制旧文件（不覆盖已有文件，保留 desktop.ini）\n• 迁移后清理旧文件：${config.folders.cleanupOldFilesAfterMigration ? "是" : "否（保留原目录）"}\n\n确定继续吗？`,
        `Migrate all non-OneDrive Windows user folders to:\n${config.folders.targetParentDirectory}\n\n• Auto-snapshot before migration\n• Safe non-overwriting copy (preserves desktop.ini)\n• Clean up old files: ${config.folders.cleanupOldFilesAfterMigration ? "Yes" : "No (keep originals)"}\n\nProceed?`,
        `OneDrive 管理外のすべての標準ユーザーフォルダーを以下へ安全に移行します：\n${config.folders.targetParentDirectory}\n\n• 移行前にスナップショットを自動作成\n• 上書きなしの安全コピー (desktop.ini 保持)\n• 元ファイルの削除：${config.folders.cleanupOldFilesAfterMigration ? "はい" : "いいえ（保持）"}\n\n続行しますか？`,
      ),
      {
        title: t("确认迁移用户目录", "Confirm Folder Migration", "フォルダー移行の確認"),
        kind: "info",
      },
    );
    if (!ok) return;

    await runExclusive(
      t("正在迁移用户目录...", "Migrating user folders...", "ユーザーフォルダーを移行中..."),
      async () => {
        const res = await api.migrateFolders(config.folders);
        setFolders(res.folders);
        setPaths((p) => (p ? { ...p, latestSnapshotSummary: res.latestSnapshotSummary } : p));
        setHealth(await api.runHealthCheck(config));
        setStatusBarText(
          t(
            `用户目录迁移完成：成功 ${res.migrated}，跳过 ${res.skipped}，失败 ${res.failed}`,
            `Folder migration done: ${res.migrated} migrated, ${res.skipped} skipped, ${res.failed} failed`,
            `移行完了：成功 ${res.migrated} / スキップ ${res.skipped} / 失敗 ${res.failed}`,
          ),
        );
      },
    );
  };

  const handleRestoreSnapshot = async () => {
    if (!config) return;
    const ok = await confirm(
      t(
        "确定将用户目录系统指向还原到最新快照？",
        "Restore Windows Known Folder pointers from the latest snapshot?",
        "ユーザーフォルダーの参照先を最新スナップショットに復元しますか？",
      ),
      {
        title: t("确认还原快照", "Restore Snapshot", "スナップショット復元"),
        kind: "warning",
      },
    );
    if (!ok) return;

    await runExclusive(
      t("正在从快照还原用户目录...", "Restoring snapshot...", "スナップショットから復元中..."),
      async () => {
        const res = await api.restoreFoldersSnapshot(config.folders.targetParentDirectory);
        setFolders(res.folders);
        setPaths((p) => (p ? { ...p, latestSnapshotSummary: res.latestSnapshotSummary } : p));
        setHealth(await api.runHealthCheck(config));
        setStatusBarText(
          t(
            `快照还原完成：恢复 ${res.restored} 项，失败 ${res.failed} 项`,
            `Snapshot restored: ${res.restored} ok, ${res.failed} failed`,
            `復元完了：成功 ${res.restored} 件 / 失敗 ${res.failed} 件`,
          ),
        );
      },
    );
  };

  const handleRestoreDefaults = async () => {
    if (!config) return;
    const ok = await confirm(
      t(
        "确定将所有非 OneDrive 的用户目录指向还原为 Windows 默认路径 (%USERPROFILE%\\...)？\n（仅恢复系统目录指向，不会删除目标盘中的文件）",
        "Reset all non-OneDrive user folders back to Windows defaults (%USERPROFILE%\\...)?\n(Files in target drive will NOT be deleted.)",
        "OneDrive 以外のフォルダー参照先を Windows 既定パス (%USERPROFILE%\\...) に戻しますか？\n（移行先ドライブ内のファイルは削除されません）",
      ),
      {
        title: t("确认还原 Windows 默认路径", "Restore Defaults", "既定パスの復元"),
        kind: "warning",
      },
    );
    if (!ok) return;

    await runExclusive(
      t("正在还原 Windows 默认用户目录...", "Restoring default paths...", "既定パスに復元中..."),
      async () => {
        const res = await api.restoreFoldersDefaults(
          config.folders.skipOneDriveManaged,
          config.folders.targetParentDirectory,
        );
        setFolders(res.folders);
        setPaths((p) => (p ? { ...p, latestSnapshotSummary: res.latestSnapshotSummary } : p));
        setHealth(await api.runHealthCheck(config));
        setStatusBarText(
          t(
            `默认路径还原完成：恢复 ${res.restored} 项，失败 ${res.failed} 项`,
            `Defaults restored: ${res.restored} ok, ${res.failed} failed`,
            `既定パスへの復元完了：成功 ${res.restored} 件 / 失敗 ${res.failed} 件`,
          ),
        );
      },
    );
  };

  const handleApplyLanguage = async () => {
    if (!config) return;
    await runExclusive(
      t(
        "正在配置系统语言包、输入法与区域设置...",
        "Applying system language packs, IMEs & locale settings...",
        "システム言語パック・IME・地域設定を適用中...",
      ),
      async () => {
        const res = await api.applyLanguageSettings(config.language, config.network);
        setLangStatus(res.status);
        setHealth(await api.runHealthCheck(config));

        const sections: string[] = [];
        if (res.appliedImmediately.length > 0) {
          sections.push(
            `${t("【已立即生效 / 已就绪】", "[Applied / Ready]", "【即時反映済み】")}\n${res.appliedImmediately.map((s) => `• ${s}`).join("\n")}`,
          );
        }
        if (res.pendingSignoutOrReboot.length > 0) {
          sections.push(
            `${t("【需注销或重启后生效】", "[Pending Sign-out / Reboot]", "【サインアウトまたは再起動後に反映】")}\n${res.pendingSignoutOrReboot.map((s) => `• ${s}`).join("\n")}`,
          );
        }
        if (res.warnings.length > 0) {
          sections.push(
            `${t("【提示】", "[Warnings]", "【注意事項】")}\n${res.warnings.map((s) => `• ${s}`).join("\n")}`,
          );
        }
        const reportText =
          sections.join("\n\n") ||
          t("系统语言与区域配置已完成。", "Language settings applied.", "言語設定が完了しました。");

        if (res.requiresReboot || res.requiresSignout) {
          setStatusBarText(
            t(
              "语言配置已完成（部分区域/界面设置需重启或注销后完全生效）",
              "Language setup done (reboot/sign-out required for locale/UI changes)",
              "言語設定完了（一部の変更は再起動・サインアウト後に反映されます）",
            ),
          );
          const rebootNow = await confirm(
            `${reportText}\n\n${t(
              "是否现在立即重启 Windows 以使所有语言与防乱码设置完全生效？（点击“稍后手动处理”不会重启系统）",
              "Restart Windows now so all locale and UI language changes take full effect?",
              "すべての言語・ロケール変更を有効にするため、今すぐ Windows を再起動しますか？",
            )}`,
            {
              title: t("多语言环境配置完成", "Language Setup Complete", "言語環境設定の完了"),
              kind: "info",
              okLabel: t("立即重启 Windows", "Restart Windows Now", "今すぐ再起動"),
              cancelLabel: t("稍后手动处理", "Later", "後で手動で行う"),
            },
          );
          if (rebootNow) {
            await api.restartComputer();
            setStatusBarText(
              t("系统将在 3 秒后重启...", "Restarting Windows in 3s...", "3 秒後に再起動します..."),
            );
          }
        } else {
          setStatusBarText(
            t("多语言输入法与配置已立即生效", "Language & IME changes applied", "言語・IME 設定が反映されました"),
          );
          await message(reportText, {
            title: t("多语言环境配置完成", "Language Setup Complete", "言語環境設定の完了"),
            kind: "info",
          });
        }
      },
    );
  };

  const handleDetectSoftwareGroup = async (group: SoftwareGroup) => {
    if (!config) return;
    const groupItems = config.softwareCatalog.filter((s) => (s.group ?? "general") === group);
    setStatusBarText(
      t("正在检测软件安装状态...", "Detecting software status...", "ソフトの導入状態を検出中..."),
    );
    const list = await api.detectAllSoftware(groupItems);
    setSwStatuses((prev) => ({ ...prev, ...Object.fromEntries(list.map((s) => [s.id, s])) }));
    const okCount = list.filter((s) => s.status === "installed").length;
    setStatusBarText(
      t(
        `检测完成：${okCount}/${list.length} 已就绪`,
        `Detected: ${okCount}/${list.length} installed`,
        `検出完了：${okCount}/${list.length} 件導入済`,
      ),
    );
  };

  const handleInstallSingleSoftware = async (item: SoftwareItemConfig) => {
    if (!config) return;
    await runExclusive(
      t(`正在安装 ${item.name}...`, `Installing ${item.name}...`, `${item.name} をインストール中...`),
      async () => {
        setSwStatuses((prev) => ({
          ...prev,
          [item.id]: {
            id: item.id,
            status: "installing",
            installedVersion: "-",
            statusMessage: t("安装中...", "Installing...", "インストール中..."),
          },
        }));
        const res = await api.installSoftwareItem(item, config.network);
        setSwStatuses((prev) => ({ ...prev, [item.id]: res }));
        setHealth(await api.runHealthCheck(config));
        setStatusBarText(
          res.status === "installed"
            ? t(`${item.name} 安装完成`, `${item.name} installed`, `${item.name} の導入が完了しました`)
            : t(`${item.name} 安装失败，请查看日志`, `${item.name} failed (see logs)`, `${item.name} の導入に失敗しました`),
        );
      },
    );
  };

  const handleInstallSelectedSoftwareGroup = async (group: SoftwareGroup) => {
    if (!config) return;
    const selected = config.softwareCatalog.filter(
      (s) => (s.group ?? "general") === group && s.isSelected,
    );
    await runExclusive(
      t("正在批量安装已勾选软件...", "Installing selected software...", "選択したソフトを一括導入中..."),
      async () => {
        let ok = 0;
        let fail = 0;
        for (const item of selected) {
          setSwStatuses((prev) => ({
            ...prev,
            [item.id]: {
              id: item.id,
              status: "installing",
              installedVersion: "-",
              statusMessage: t("安装中...", "Installing...", "インストール中..."),
            },
          }));
          const res = await api.installSoftwareItem(item, config.network);
          setSwStatuses((prev) => ({ ...prev, [item.id]: res }));
          if (res.status === "installed") ok++;
          else fail++;
        }
        setHealth(await api.runHealthCheck(config));
        setStatusBarText(
          t(
            `软件安装完成：成功 ${ok}，失败 ${fail}`,
            `Install complete: ${ok} succeeded, ${fail} failed`,
            `インストール完了：成功 ${ok} / 失敗 ${fail}`,
          ),
        );
      },
    );
  };

  const handleDetectAiCli = async () => {
    if (!config) return;
    setStatusBarText(t("正在检测 AI CLI 状态...", "Detecting AI CLIs...", "AI CLI を検出中..."));
    const list = await api.detectAllAiCli(config.aiCliTools);
    setAiStatuses(Object.fromEntries(list.map((a) => [a.id, a])));
    const okCount = list.filter((a) => a.status === "installed").length;
    setStatusBarText(
      t(
        `AI CLI 检测完成：${okCount}/${list.length} 已就绪`,
        `AI CLI detected: ${okCount}/${list.length} ready`,
        `AI CLI 検出完了：${okCount}/${list.length} 件準備完了`,
      ),
    );
  };

  const handleInstallSingleAiCli = async (item: AiCliItemConfig) => {
    if (!config) return;
    await runExclusive(
      t(
        `正在通过 PowerShell 安装 ${item.name}...`,
        `Installing ${item.name} via PowerShell...`,
        `PowerShell で ${item.name} を導入中...`,
      ),
      async () => {
        setAiStatuses((prev) => ({
          ...prev,
          [item.id]: {
            id: item.id,
            status: "installing",
            installedVersion: "-",
            statusMessage: t("正在安装...", "Installing...", "インストール中..."),
          },
        }));
        const res = await api.installAiCliItem(item, config.network);
        setAiStatuses((prev) => ({ ...prev, [item.id]: res }));
        setStatusBarText(
          res.status === "installed"
            ? t(
                `${item.name} 安装完成（重开终端生效）`,
                `${item.name} installed (reopen terminal)`,
                `${item.name} 導入完了（ターミナル再起動で有効）`,
              )
            : t(`${item.name} 安装失败，请查看日志`, `${item.name} failed`, `${item.name} 導入失敗`),
        );
      },
    );
  };

  const handleInstallSelectedAiCli = async () => {
    if (!config) return;
    const selected = config.aiCliTools.filter((tItem) => tItem.isSelected);
    await runExclusive(
      t("正在安装已勾选 AI CLI...", "Installing selected AI CLIs...", "選択した AI CLI を導入中..."),
      async () => {
        let ok = 0;
        let fail = 0;
        for (const item of selected) {
          setAiStatuses((prev) => ({
            ...prev,
            [item.id]: {
              id: item.id,
              status: "installing",
              installedVersion: "-",
              statusMessage: t("正在安装...", "Installing...", "インストール中..."),
            },
          }));
          const res = await api.installAiCliItem(item, config.network);
          setAiStatuses((prev) => ({ ...prev, [item.id]: res }));
          if (res.status === "installed") ok++;
          else fail++;
        }
        setStatusBarText(
          t(
            `AI CLI 安装完成：成功 ${ok}，失败 ${fail}（重开终端刷新 PATH）`,
            `AI CLI done: ${ok} ok, ${fail} failed (reopen terminal)`,
            `AI CLI 完了：成功 ${ok} / 失敗 ${fail}（ターミナルを再起動してください）`,
          ),
        );
      },
    );
  };

  const handleRunSingleTerminalStep = async (step: TerminalStepUiItem) => {
    if (!config) return;
    await runExclusive(`${step.title}...`, async () => {
      setTerminalSteps((prev) =>
        prev.map((s) =>
          s.id === step.id ? { ...s, state: "running", statusMessage: "..." } : s,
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
      setStatusBarText(res.message);
    });
  };

  const handleRunSelectedTerminalSteps = async () => {
    if (!config) return;
    const selected = terminalSteps.filter((s) => s.isSelected);
    await runExclusive(
      t("正在执行终端美化步骤...", "Running terminal beautify steps...", "ターミナル美化を実行中..."),
      async () => {
        let ok = 0;
        let fail = 0;
        for (const step of selected) {
          setTerminalSteps((prev) =>
            prev.map((s) =>
              s.id === step.id ? { ...s, state: "running", statusMessage: "..." } : s,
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
          t(
            `终端美化完成：成功 ${ok}，失败 ${fail}（重开 Windows Terminal 生效）`,
            `Terminal setup done: ${ok} ok, ${fail} failed (reopen Windows Terminal)`,
            `ターミナル美化完了：成功 ${ok} / 失敗 ${fail}（WT を再起動してください）`,
          ),
        );
      },
    );
  };

  const handleRunOneClick = async () => {
    if (!config) return;
    const p = config.pipeline;
    const planned: string[] = [];
    if (p.includeFolders) {
      planned.push(
        `• ${t("用户目录重定向", "Known Folders Redirection", "ユーザーフォルダー移行")} → ${config.folders.targetParentDirectory}`,
      );
    }
    if (p.includeLanguage) {
      planned.push(
        `• ${t("系统语言与区域（中/英/日语言包、输入法与防乱码）", "System Language & Region (CN/EN/JP packs, IMEs & locale)", "システム言語と地域（中/英/日パック・IME・ロケール）")}`,
      );
    }
    if (p.includeGeneralSoftware) {
      const cnt = config.softwareCatalog.filter(
        (s) => (s.group ?? "general") === "general" && s.isSelected,
      ).length;
      planned.push(
        `• ${t(`通用软件（已选 ${cnt} 款）`, `General Software (${cnt} selected)`, `一般ソフトウェア (${cnt} 件)`)}`,
      );
    }
    if (p.includeTerminalBeautify) {
      const cnt = terminalSteps.filter((s) => s.isSelected).length;
      planned.push(
        `• ${t(`内置终端美化方案（${cnt} 步，预设 ${config.terminal.promptPreset}）`, `Terminal Beautification (${cnt} steps, ${config.terminal.promptPreset})`, `内蔵ターミナル美化 (${cnt} ステップ, ${config.terminal.promptPreset})`)}`,
      );
    }
    if (p.includeDevSoftware) {
      const cnt = config.softwareCatalog.filter(
        (s) => s.group === "dev" && s.isSelected,
      ).length;
      planned.push(
        `• ${t(`开发软件（已选 ${cnt} 款）`, `Developer Software (${cnt} selected)`, `開発ソフトウェア (${cnt} 件)`)}`,
      );
    }
    if (p.includeAiCli) {
      const names = config.aiCliTools
        .filter((a) => a.isSelected)
        .map((a) => a.name)
        .join(" / ");
      planned.push(`• ${t("AI 编程软件", "AI Coding Tools", "AI ツール")} (${names || "-"})`);
    }

    if (planned.length === 0) {
      await message(
        t(
          "请先在卡片下方勾选至少一个要执行的模块。",
          "Please select at least one module to run.",
          "実行するモジュールを少なくとも 1 つ選択してください。",
        ),
        { title: t("未选择模块", "No Module Selected", "未選択"), kind: "warning" },
      );
      return;
    }

    const ok = await confirm(
      `${t(
        `即将按严格依赖顺序一键执行以下已勾选的 ${planned.length} 个模块：`,
        `Ready to execute the following ${planned.length} selected modules in dependency order:`,
        `選択された ${planned.length} 個のモジュールを依存順に一括実行します：`,
      )}\n\n${planned.join("\n")}\n\n${t(
        "未勾选的模块将直接跳过。确定开始执行吗？",
        "Unchecked modules will be skipped. Start now?",
        "未選択のモジュールはスキップされます。開始しますか？",
      )}`,
      {
        title: t("一键按序执行确认", "Confirm One-Click Setup", "一括実行の確認"),
        kind: "info",
      },
    );
    if (!ok) return;

    await runExclusive(
      t(
        "正在按序执行已勾选的一键配置模块...",
        "Running selected setup modules...",
        "選択したモジュールを順次実行中...",
      ),
      async () => {
        const stepIds = terminalSteps.filter((s) => s.isSelected).map((s) => s.id);
        const res = await api.runFullPipeline(config, stepIds);
        const [inspected, lang, swList, aiList, report] = await Promise.all([
          api.inspectFolders(config.folders.targetParentDirectory),
          api.inspectLanguageStatus(),
          api.detectAllSoftware(config.softwareCatalog),
          api.detectAllAiCli(config.aiCliTools),
          api.runHealthCheck(config),
        ]);
        setFolders(inspected);
        setLangStatus(lang);
        setSwStatuses(Object.fromEntries(swList.map((s) => [s.id, s])));
        setAiStatuses(Object.fromEntries(aiList.map((a) => [a.id, a])));
        setHealth(report);
        setStatusBarText(res.summary);

        const extraBlocks: string[] = [];
        if (res.rebootReasons.length > 0) {
          extraBlocks.push(
            `${t("【需注销或重启后完全生效】", "[Pending Sign-out / Reboot]", "【サインアウトまたは再起動後に反映】")}\n${res.rebootReasons.map((r) => `• ${r}`).join("\n")}`,
          );
        }
        if (res.warnings.length > 0) {
          extraBlocks.push(
            `${t("【提示】", "[Warnings]", "【注意事項】")}\n${res.warnings.map((w) => `• ${w}`).join("\n")}`,
          );
        }
        extraBlocks.push(
          t(
            "提示：若安装了终端软件或 AI CLI，请完全关闭所有 Windows Terminal 窗口后重新打开以刷新 PATH。",
            "Tip: Completely close and reopen Windows Terminal so updated PATH and themes take effect.",
            "ヒント：PATH とテーマを反映するため、Windows Terminal を一度すべて閉じてから開き直してください。",
          ),
        );
        const fullMsg = `${res.summary}\n\n${extraBlocks.join("\n\n")}`;

        if (res.requiresReboot || res.requiresSignout) {
          const rebootNow = await confirm(
            `${fullMsg}\n\n${t(
              "是否现在立即重启 Windows 以使语言/防乱码设置完全生效？（点击“稍后手动处理”不会重启系统）",
              "Restart Windows now so language & locale settings take full effect?",
              "言語とロケール設定を有効にするため、今すぐ Windows を再起動しますか？",
            )}`,
            {
              title: t("执行完成（需重启生效）", "Setup Complete (Reboot Needed)", "完了（再起動が必要）"),
              kind: "info",
              okLabel: t("立即重启 Windows", "Restart Now", "今すぐ再起動"),
              cancelLabel: t("稍后手动处理", "Later", "後で手動で行う"),
            },
          );
          if (rebootNow) {
            await api.restartComputer();
            setStatusBarText(
              t("系统将在 3 秒后重启...", "Restarting Windows in 3s...", "3 秒後に再起動します..."),
            );
          }
        } else {
          await message(fullMsg, {
            title: t("执行完成", "Setup Complete", "実行完了"),
            kind: "info",
          });
        }
      },
    );
  };

  const copyToClipboard = async (text: string, label: string) => {
    try {
      await navigator.clipboard.writeText(text.trim());
      setStatusBarText(`${t("已复制", "Copied", "コピー完了")}: ${label}`);
    } catch {
      setStatusBarText(t("复制失败", "Copy failed", "コピー失敗"));
    }
  };

  const navItems: { key: PageKey; label: string; icon: typeof Home }[] = [
    { key: "overview", label: t("概览与一键执行", "Overview & Run", "概要・一括実行"), icon: Home },
    { key: "folders", label: t("用户目录重定向", "Known Folders", "フォルダー移行"), icon: FolderKanban },
    { key: "language", label: t("系统语言与区域", "System Language", "システム言語・地域"), icon: Languages },
    { key: "general", label: t("通用软件", "General Software", "一般ソフト"), icon: Package },
    { key: "dev", label: t("开发软件", "Dev Software", "開発ソフト"), icon: Code2 },
    { key: "aicli", label: t("AI 软件", "AI Tools", "AI ツール"), icon: Bot },
    { key: "terminal", label: t("终端美化方案", "Terminal Theme", "ターミナル美化"), icon: Terminal },
  ];

  const uiLangOptions: { code: UiLang; label: string }[] = [
    { code: "zh-CN", label: "中文" },
    { code: "en", label: "EN" },
    { code: "ja", label: "日本語" },
  ];

  return (
    <I18nProvider lang={uiLang} setLang={handleChangeUiLang}>
      <div className="flex h-screen flex-col bg-[#11111b] text-[#cdd6f4] select-none">
        {/* Main Body */}
        <div className="flex min-h-0 flex-1 overflow-hidden">
          {/* Sidebar */}
          <aside className="flex w-56 shrink-0 flex-col border-r border-[#313244] bg-[#181825]/95 p-3">
            <div className="mb-3 flex items-center gap-2.5 px-2 pt-1">
              <img
                src="/app-icon.png"
                alt="WocowWinKit"
                className="h-8 w-8 rounded-lg shadow"
              />
              <div className="min-w-0">
                <div className="truncate text-sm font-bold tracking-tight text-[#cdd6f4]">
                  WocowWinKit
                </div>
                <div className="text-[11px] font-medium text-[#89b4fa]">
                  {paths?.appVersion ?? "v2.6.1"} · Tauri
                </div>
              </div>
            </div>

            {/* UI Language Switcher Pill Bar */}
            <div className="mb-3 flex items-center gap-1 rounded-xl border border-[#313244] bg-[#11111b]/80 p-1">
              <Globe className="ml-1.5 mr-0.5 h-3.5 w-3.5 shrink-0 text-[#7f849c]" />
              {uiLangOptions.map((opt) => {
                const active = uiLang === opt.code;
                return (
                  <button
                    key={opt.code}
                    onClick={() => handleChangeUiLang(opt.code)}
                    className={`flex-1 rounded-lg px-1.5 py-1 text-[11px] font-semibold transition ${
                      active
                        ? "bg-[#89b4fa] text-[#11111b]"
                        : "text-[#9399b2] hover:bg-[#313244]/70 hover:text-[#cdd6f4]"
                    }`}
                  >
                    {opt.label}
                  </button>
                );
              })}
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
                <span className="truncate">
                  {t("网络、配置与日志", "Network & Logs", "プロキシ・設定・ログ")}
                </span>
              </button>
            </div>
          </aside>

          {/* Page Viewport */}
          <main className="min-w-0 flex-1 overflow-hidden p-5 select-text">
            {!config ? (
              <div className="flex h-full items-center justify-center gap-2 text-sm text-[#9399b2]">
                <Loader2 className="h-5 w-5 animate-spin text-[#89b4fa]" />
                {t("正在加载配置...", "Loading configuration...", "設定を読み込み中...")}
              </div>
            ) : (
              <>
                {activePage === "overview" && (
                  <OverviewPage
                    config={config}
                    health={health}
                    terminalStepsCount={{
                      selected: terminalSteps.filter((s) => s.isSelected).length,
                      total: terminalSteps.length,
                    }}
                    isBusy={isBusy}
                    onChangePipeline={(nextPipeline) => {
                      const next = { ...config, pipeline: nextPipeline };
                      setConfig(next);
                      handleSaveConfig(next);
                    }}
                    onRefreshHealth={handleRefreshHealth}
                    onRunOneClick={handleRunOneClick}
                  />
                )}

                {activePage === "folders" && (
                  <FoldersPage
                    settings={config.folders}
                    folders={folders}
                    latestSnapshotSummary={
                      paths?.latestSnapshotSummary ??
                      t("尚未生成目录快照", "No snapshot yet", "スナップショット未作成")
                    }
                    isBusy={isBusy}
                    onChangeSettings={(next) => setConfig({ ...config, folders: next })}
                    onBrowseFolder={handleBrowseFolder}
                    onInspect={async () => {
                      setFolders(await api.inspectFolders(config.folders.targetParentDirectory));
                      setStatusBarText(
                        t("已刷新目录状态", "Refreshed folder status", "フォルダー状態を更新しました"),
                      );
                    }}
                    onMigrate={handleMigrateFolders}
                    onRestoreSnapshot={handleRestoreSnapshot}
                    onRestoreDefaults={handleRestoreDefaults}
                  />
                )}

                {activePage === "language" && (
                  <LanguagePage
                    settings={config.language}
                    status={langStatus}
                    isBusy={isBusy}
                    onChangeSettings={(next) => setConfig({ ...config, language: next })}
                    onRefreshStatus={async () => {
                      const [lang, report] = await Promise.all([
                        api.inspectLanguageStatus(),
                        api.runHealthCheck(config),
                      ]);
                      setLangStatus(lang);
                      setHealth(report);
                      setStatusBarText(
                        t("已刷新系统多语言状态", "Refreshed system languages", "システム言語状態を更新しました"),
                      );
                    }}
                    onApply={handleApplyLanguage}
                    onSaveConfig={() => handleSaveConfig()}
                    onPresetAddChineseKeepEnglishUi={() => {
                      const next: AppConfig = {
                        ...config,
                        language: {
                          installZhCnPack: true,
                          installEnUsPack: false,
                          installJaJpPack: false,
                          addZhCnIme: true,
                          addEnUsKeyboard: true,
                          addJaJpIme: false,
                          keepEnglishInputFirst: true,
                          targetSystemLocale: "zh-CN",
                          targetDisplayLanguage: "",
                          targetRegionPreset: "",
                        },
                      };
                      setConfig(next);
                      handleSaveConfig(next);
                      setStatusBarText(
                        t(
                          "已应用预设：补齐中文包/微软拼音/GBK 防乱码，保留原界面语言",
                          "Preset applied: Add Chinese Pack, Pinyin IME & zh-CN Locale (keep current UI)",
                          "プリセット適用：中国語パック・ピンイン・GBK 防文字化け（表示言語維持）",
                        ),
                      );
                    }}
                    onPresetTrilingual={() => {
                      const next: AppConfig = {
                        ...config,
                        language: {
                          ...config.language,
                          installZhCnPack: true,
                          installEnUsPack: true,
                          installJaJpPack: true,
                          addZhCnIme: true,
                          addEnUsKeyboard: true,
                          addJaJpIme: true,
                          keepEnglishInputFirst: true,
                        },
                      };
                      setConfig(next);
                      handleSaveConfig(next);
                      setStatusBarText(
                        t(
                          "已应用预设：同时勾选 中 + 英 + 日 语言包与三语输入法（英语排第一）",
                          "Preset applied: CN + EN + JP Language Packs & IMEs (English first)",
                          "プリセット適用：中・英・日 3言語パックと IME 一括追加（英語先頭）",
                        ),
                      );
                    }}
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
                      setStatusBarText(`${t("已添加", "Added", "追加完了")}: ${item.name}`);
                    }}
                    onRemoveItem={(id) => {
                      const next = {
                        ...config,
                        softwareCatalog: config.softwareCatalog.filter((s) => s.id !== id),
                      };
                      setConfig(next);
                      handleSaveConfig(next);
                      setStatusBarText(t("已从清单移除", "Removed item", "リストから削除しました"));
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
                        aiCliTools: config.aiCliTools.map((tItem) =>
                          tItem.id === id ? { ...tItem, ...patch } : tItem,
                        ),
                      })
                    }
                    onDetectAll={handleDetectAiCli}
                    onInstallSelected={handleInstallSelectedAiCli}
                    onInstallSingle={handleInstallSingleAiCli}
                    onOpenInTerminal={async (item) => {
                      try {
                        await api.openAiCliInTerminal(item, config.network);
                        setStatusBarText(
                          t(
                            `已在新 PowerShell 窗口启动 ${item.name}`,
                            `Opened ${item.name} installer in PowerShell`,
                            `新しい PowerShell ウィンドウで ${item.name} を起動しました`,
                          ),
                        );
                      } catch (err) {
                        await message(String(err), {
                          title: t("打开终端失败", "Failed to Open Terminal", "起動失敗"),
                          kind: "error",
                        });
                      }
                    }}
                    onCopyText={copyToClipboard}
                    onCopyAll={() => {
                      const selected = config.aiCliTools.filter(
                        (tItem) => tItem.isSelected && tItem.powerShellInstallCommand.trim(),
                      );
                      if (selected.length === 0) return;
                      const block = selected
                        .map((tItem) => `# ${tItem.name}\n${tItem.powerShellInstallCommand.trim()}`)
                        .join("\n\n");
                      copyToClipboard(block, `${selected.length} AI CLI commands`);
                    }}
                    onResetDefaults={async () => {
                      const defaults = await api.getDefaultAiCliTools();
                      const next = { ...config, aiCliTools: defaults };
                      setConfig(next);
                      await api.saveConfig(next);
                      const list = await api.detectAllAiCli(defaults);
                      setAiStatuses(Object.fromEntries(list.map((a) => [a.id, a])));
                      setStatusBarText(
                        t("已恢复默认命令", "Restored default commands", "既定コマンドを復元しました"),
                      );
                    }}
                    onSaveConfig={() => handleSaveConfig()}
                  />
                )}

                {activePage === "terminal" && (
                  <TerminalPage
                    settings={config.terminal}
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
                      setStatusBarText(
                        t("正在检测 GitHub DNS...", "Checking GitHub DNS...", "GitHub DNS を確認中..."),
                      );
                      const [hijacked, detail] = await api.checkGitHubDns();
                      setHealth((h) =>
                        h
                          ? { ...h, gitHubDnsHijacked: hijacked, gitHubDnsDetail: detail }
                          : h,
                      );
                      setStatusBarText(`GitHub DNS: ${detail}`);
                      if (hijacked) {
                        await message(
                          `${detail}\n\n${t(
                            "建议检查 C:\\Windows\\System32\\drivers\\etc\\hosts 中的残留记录。",
                            "Check C:\\Windows\\System32\\drivers\\etc\\hosts for stale loopback entries.",
                            "C:\\Windows\\System32\\drivers\\etc\\hosts に不要なループバック設定がないか確認してください。",
                          )}`,
                          { title: "GitHub DNS", kind: "warning" },
                        );
                      }
                    }}
                    onSaveConfig={() => handleSaveConfig()}
                    onImportConfig={async () => {
                      const picked = await open({
                        title: t("导入 WocowWinKit 配置", "Import WocowWinKit Config", "設定のインポート"),
                        filters: [{ name: "JSON", extensions: ["json"] }],
                      });
                      if (typeof picked === "string") {
                        const imported = await api.importConfig(picked);
                        if (imported.uiLanguage) {
                          setUiLang(resolveInitialUiLang(imported.uiLanguage));
                        }
                        setConfig(imported);
                        setFolders(
                          await api.inspectFolders(imported.folders.targetParentDirectory),
                        );
                        setLangStatus(await api.inspectLanguageStatus());
                        setHealth(await api.runHealthCheck(imported));
                        const [swList, aiList] = await Promise.all([
                          api.detectAllSoftware(imported.softwareCatalog),
                          api.detectAllAiCli(imported.aiCliTools),
                        ]);
                        setSwStatuses(Object.fromEntries(swList.map((s) => [s.id, s])));
                        setAiStatuses(Object.fromEntries(aiList.map((a) => [a.id, a])));
                        setStatusBarText(`${t("已导入配置", "Imported", "インポート完了")} <- ${picked}`);
                      }
                    }}
                    onExportConfig={async () => {
                      const target = await save({
                        title: t("导出 WocowWinKit 配置", "Export WocowWinKit Config", "設定のエクスポート"),
                        defaultPath: "wocow-config.json",
                        filters: [{ name: "JSON", extensions: ["json"] }],
                      });
                      if (typeof target === "string") {
                        await api.exportConfig(target, config);
                        setStatusBarText(`${t("已导出配置", "Exported", "エクスポート完了")} -> ${target}`);
                      }
                    }}
                    onOpenBackups={() => api.openBackupsFolder()}
                    onOpenLogs={() => api.openLogsFolder()}
                    onCopyLogs={() =>
                      copyToClipboard(
                        logs.map((l) => l.formatted).join("\n"),
                        `${logs.length} logs`,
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
            {t("配置:", "Config:", "設定:")} {paths?.configFilePath ?? "wocow-config.json"}
          </span>
        </footer>
      </div>
    </I18nProvider>
  );
}
