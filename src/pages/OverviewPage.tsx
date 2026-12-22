import {
  AlertTriangle,
  Bot,
  CheckCircle2,
  Code2,
  Package,
  Play,
  RefreshCw,
  Shield,
  Terminal,
  FolderKanban,
  Languages,
  Globe,
  Sparkles,
  XCircle,
} from "lucide-react";
import { useI18n } from "../i18n";
import type {
  AppConfig,
  EnvironmentHealthReport,
  PipelineSettingsConfig,
} from "../types";

interface Props {
  config: AppConfig;
  health: EnvironmentHealthReport | null;
  terminalStepsCount: { selected: number; total: number };
  isBusy: boolean;
  onChangePipeline: (next: PipelineSettingsConfig) => void;
  onRefreshHealth: () => void;
  onRunOneClick: () => void;
}

function BoolBadge({
  ok,
  trueText,
  falseText,
}: {
  ok: boolean;
  trueText: string;
  falseText: string;
}) {
  return ok ? (
    <span className="inline-flex items-center gap-1 text-xs font-medium text-[#a6e3a1]">
      <CheckCircle2 className="h-3.5 w-3.5" />
      {trueText}
    </span>
  ) : (
    <span className="inline-flex items-center gap-1 text-xs font-medium text-[#f38ba8]">
      <XCircle className="h-3.5 w-3.5" />
      {falseText}
    </span>
  );
}

export function OverviewPage({
  config,
  health,
  terminalStepsCount,
  isBusy,
  onChangePipeline,
  onRefreshHealth,
  onRunOneClick,
}: Props) {
  const { t } = useI18n();
  const p = config.pipeline;

  const langPacksList = [
    config.language.installZhCnPack && "zh-CN",
    config.language.installEnUsPack && "en-US",
    config.language.installJaJpPack && "ja-JP",
  ]
    .filter(Boolean)
    .join("/");
  const langImesList = [
    config.language.addEnUsKeyboard && "EN",
    config.language.addZhCnIme && "CN",
    config.language.addJaJpIme && "JP",
  ]
    .filter(Boolean)
    .join("+");

  const generalItems = config.softwareCatalog.filter(
    (s) => (s.group ?? "general") === "general",
  );
  const generalSelected = generalItems.filter((s) => s.isSelected).length;

  const devItems = config.softwareCatalog.filter((s) => s.group === "dev");
  const devSelected = devItems.filter((s) => s.isSelected).length;

  const aiSelected = config.aiCliTools.filter((a) => a.isSelected).length;

  const readyTxt = t("已就绪", "Ready", "準備完了");
  const missingTxt = t("未安装", "Not installed", "未導入");

  const moduleCards: {
    key: keyof PipelineSettingsConfig;
    title: string;
    detail: string;
    icon: typeof FolderKanban;
    accent: string;
  }[] = [
    {
      key: "includeFolders",
      title: t("1. 用户目录重定向", "1. Known Folders Redirect", "1. ユーザーフォルダー移行"),
      detail: `12 → ${config.folders.targetParentDirectory}`,
      icon: FolderKanban,
      accent: "text-[#f9e2af]",
    },
    {
      key: "includeLanguage",
      title: t("2. 系统语言与区域", "2. System Language & Region", "2. システム言語と地域"),
      detail: t(
        `语言包 [${langPacksList || "无"}] · 输入法 [${langImesList || "无"}]`,
        `Packs [${langPacksList || "-"}] · IME [${langImesList || "-"}]`,
        `パック [${langPacksList || "-"}] · IME [${langImesList || "-"}]`,
      ),
      icon: Languages,
      accent: "text-[#f5c2e7]",
    },
    {
      key: "includeGeneralSoftware",
      title: t("3. 通用软件", "3. General Software", "3. 一般ソフトウェア"),
      detail: t(
        `已选 ${generalSelected}/${generalItems.length} 款（PS7 / WT / 终端 CLI）`,
        `${generalSelected}/${generalItems.length} selected (PS7 / WT / CLI)`,
        `${generalSelected}/${generalItems.length} 件選択 (PS7 / WT / CLI)`,
      ),
      icon: Package,
      accent: "text-[#89b4fa]",
    },
    {
      key: "includeTerminalBeautify",
      title: t("4. 终端美化方案", "4. Terminal Beautification", "4. ターミナル美化"),
      detail: t(
        `已选 ${terminalStepsCount.selected}/${terminalStepsCount.total} 步（预设 ${config.terminal.promptPreset}）`,
        `${terminalStepsCount.selected}/${terminalStepsCount.total} steps (preset: ${config.terminal.promptPreset})`,
        `${terminalStepsCount.selected}/${terminalStepsCount.total} ステップ (${config.terminal.promptPreset})`,
      ),
      icon: Terminal,
      accent: "text-[#cba6f7]",
    },
    {
      key: "includeDevSoftware",
      title: t("5. 开发软件", "5. Developer Software", "5. 開発ソフトウェア"),
      detail: t(
        `已选 ${devSelected}/${devItems.length} 款（Git / Tauri / .NET / Python）`,
        `${devSelected}/${devItems.length} selected (Git / Tauri / .NET / Python)`,
        `${devSelected}/${devItems.length} 件選択 (Git / Tauri / .NET / Python)`,
      ),
      icon: Code2,
      accent: "text-[#a6e3a1]",
    },
    {
      key: "includeAiCli",
      title: t("6. AI 软件", "6. AI Coding Tools", "6. AI コーディングツール"),
      detail: t(
        `已选 ${aiSelected}/${config.aiCliTools.length} 款（Antigravity / Codex / Claude）`,
        `${aiSelected}/${config.aiCliTools.length} selected (agy / codex / claude)`,
        `${aiSelected}/${config.aiCliTools.length} 件選択 (agy / codex / claude)`,
      ),
      icon: Bot,
      accent: "text-[#89dceb]",
    },
  ];

  const enabledModulesCount = moduleCards.filter((m) => p[m.key]).length;

  return (
    <div className="h-full overflow-y-auto pr-2 space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {t("概览与一键装机", "Overview & One-Click Setup", "概要とワンクリック構築")}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {t(
            "自由勾选需要执行的模块，按严格依赖顺序自动编排：用户目录重定向 → 系统语言与区域 → 通用软件 → 内置终端美化方案 → 开发软件 → AI 软件",
            "Select the modules you want and run them in strict dependency order: Known Folders → System Language → General CLI → Built-in Terminal Theme → Dev SDKs → AI Tools",
            "実行するモジュールを自由に選択し、依存順で自動構築：フォルダー移行 → システム言語 → 一般ツール → 内蔵ターミナル美化 → 開発 SDK → AI ツール",
          )}
        </p>
      </div>

      {health?.gitHubDnsHijacked && (
        <div className="flex items-start gap-3 rounded-xl border border-[#f9e2af]/40 bg-[#f9e2af]/10 p-4 text-sm text-[#f9e2af]">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0" />
          <div>
            <div className="font-semibold">
              {t(
                "检测到 GitHub DNS 回环劫持告警",
                "GitHub DNS Loopback Hijack Warning",
                "GitHub DNS ループバック警告",
              )}
            </div>
            <div className="mt-0.5 text-[#f9e2af]/85">{health.gitHubDnsDetail}</div>
          </div>
        </div>
      )}

      {/* Hero Action Card with Selectable Modules */}
      <div className="relative overflow-hidden rounded-2xl border border-[#89b4fa]/25 bg-gradient-to-br from-[#1e1e2e] via-[#1e1e2e] to-[#26263d] p-5 shadow-lg space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="space-y-1.5">
            <div className="inline-flex items-center gap-2 text-lg font-semibold text-[#cdd6f4]">
              <Sparkles className="h-5 w-5 text-[#cba6f7]" />
              {t("一键全自动配置新机", "Automated PC Environment Setup", "PC 環境ワンクリック自動構築")}
            </div>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-[#a6adc8]">
              <span>
                {t("目标父目录:", "Target Dir:", "移行先親フォルダー:")}{" "}
                <strong className="font-mono-code text-[#89b4fa]">
                  {config.folders.targetParentDirectory}
                </strong>
              </span>
              <span>|</span>
              <span>{t("PowerShell 7: 最新稳定版", "PowerShell 7: Latest Stable", "PowerShell 7: 最新安定版")}</span>
              <span>|</span>
              <span>
                {t("提示符预设:", "Prompt:", "プロンプト:")}{" "}
                <strong className="text-[#cba6f7]">{config.terminal.promptPreset}</strong>
              </span>
              <span>|</span>
              <span>
                {t("已勾选模块:", "Modules:", "選択モジュール:")}{" "}
                <strong className="text-[#a6e3a1]">
                  {enabledModulesCount} / {moduleCards.length}
                </strong>
              </span>
            </div>
          </div>

          <div className="flex items-center gap-2.5">
            <button
              disabled={isBusy}
              onClick={onRefreshHealth}
              className="inline-flex items-center gap-2 rounded-xl border border-[#45475a] bg-[#313244]/70 px-4 py-2.5 text-sm font-medium text-[#cdd6f4] transition hover:bg-[#45475a]/80 disabled:opacity-50"
            >
              <RefreshCw className={`h-4 w-4 ${isBusy ? "animate-spin" : ""}`} />
              {t("重新体检", "Re-check", "再チェック")}
            </button>
            <button
              disabled={isBusy || enabledModulesCount === 0}
              onClick={onRunOneClick}
              className="inline-flex items-center gap-2 rounded-xl bg-gradient-to-r from-[#89b4fa] to-[#cba6f7] px-5 py-2.5 text-sm font-semibold text-[#11111b] shadow-md transition hover:brightness-110 disabled:opacity-50"
            >
              <Play className="h-4 w-4 fill-current" />
              {t(
                `一键按序执行已选 (${enabledModulesCount})`,
                `Run Selected (${enabledModulesCount})`,
                `選択項目を順次実行 (${enabledModulesCount})`,
              )}
            </button>
          </div>
        </div>

        {/* Module Checkboxes Section */}
        <div className="border-t border-[#89b4fa]/15 pt-3.5 space-y-2.5">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-xs font-medium text-[#bac2de]">
              {t(
                "选择要执行的一键模块（未勾选的模块将直接跳过；各模块内部子项可在左侧对应页面微调）：",
                "Check modules to include in One-Click Run (unchecked modules are skipped; fine-tune sub-items in sidebar pages):",
                "一括実行するモジュールを選択（未選択はスキップされます。詳細項目は左メニューの各ページで調整可能）：",
              )}
            </span>
            <div className="flex items-center gap-1.5 text-xs">
              <button
                disabled={isBusy}
                onClick={() =>
                  onChangePipeline({
                    includeFolders: true,
                    includeLanguage: true,
                    includeGeneralSoftware: true,
                    includeTerminalBeautify: true,
                    includeDevSoftware: true,
                    includeAiCli: true,
                  })
                }
                className="rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1 text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
              >
                {t("全选", "Select All", "すべて選択")}
              </button>
              <button
                disabled={isBusy}
                onClick={() =>
                  onChangePipeline({
                    includeFolders: true,
                    includeLanguage: true,
                    includeGeneralSoftware: true,
                    includeTerminalBeautify: true,
                    includeDevSoftware: false,
                    includeAiCli: false,
                  })
                }
                className="rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1 text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
              >
                {t("仅系统与终端美化", "System & Terminal Only", "システムとターミナルのみ")}
              </button>
              <button
                disabled={isBusy}
                onClick={() =>
                  onChangePipeline({
                    includeFolders: false,
                    includeLanguage: false,
                    includeGeneralSoftware: false,
                    includeTerminalBeautify: false,
                    includeDevSoftware: false,
                    includeAiCli: false,
                  })
                }
                className="rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1 text-[#9399b2] hover:bg-[#45475a] hover:text-[#cdd6f4] disabled:opacity-50"
              >
                {t("全不选", "Clear All", "すべて解除")}
              </button>
            </div>
          </div>

          <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 xl:grid-cols-3">
            {moduleCards.map((mod) => {
              const Icon = mod.icon;
              const checked = p[mod.key];
              return (
                <label
                  key={mod.key}
                  className={`flex cursor-pointer items-start gap-2.5 rounded-xl border px-3.5 py-2.5 transition ${
                    checked
                      ? "border-[#89b4fa]/45 bg-[#11111b]/75"
                      : "border-[#313244]/80 bg-[#11111b]/35 opacity-65 hover:opacity-90"
                  }`}
                >
                  <input
                    type="checkbox"
                    disabled={isBusy}
                    checked={checked}
                    onChange={(e) =>
                      onChangePipeline({
                        ...p,
                        [mod.key]: e.target.checked,
                      })
                    }
                    className="mt-0.5 h-4 w-4 shrink-0 accent-[#89b4fa]"
                  />
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-1.5 text-xs font-semibold text-[#cdd6f4]">
                      <Icon className={`h-3.5 w-3.5 shrink-0 ${mod.accent}`} />
                      <span className="truncate">{mod.title}</span>
                    </div>
                    <div className="mt-0.5 truncate text-[11px] text-[#9399b2]" title={mod.detail}>
                      {mod.detail}
                    </div>
                  </div>
                </label>
              );
            })}
          </div>
        </div>
      </div>

      {/* Environment Health Grid */}
      <div>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-base font-semibold text-[#cdd6f4]">
            {t("本机环境体检状态", "System Environment Health", "現在のシステム環境診断")}
          </h2>
          {health && (
            <span className="text-xs text-[#6c7086]">
              {t("上次体检:", "Last checked:", "最終チェック:")} {health.checkedAt}
            </span>
          )}
        </div>

        <div className="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3">
          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Shield className="h-3.5 w-3.5 text-[#89b4fa]" />
              {t("权限与包管理器", "Privilege & Winget", "権限とパッケージ管理")}
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("运行模式", "Privilege", "実行モード")}</span>
                <span className="truncate font-medium text-[#cdd6f4]">
                  {health?.isAdministrator
                    ? t("管理员", "Administrator", "管理者")
                    : t("普通权限 (推荐)", "Standard User (Recommended)", "標準ユーザー (推奨)")}
                </span>
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("winget 可用", "winget", "winget")}</span>
                <BoolBadge
                  ok={!!health?.wingetAvailable}
                  trueText={t("可用", "Available", "利用可能")}
                  falseText={t("不可用", "Unavailable", "利用不可")}
                />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Terminal className="h-3.5 w-3.5 text-[#74c7ec]" />
              {t("PowerShell 环境", "PowerShell Runtime", "PowerShell 環境")}
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">PowerShell 7</span>
                <BoolBadge
                  ok={!!health?.powerShell7Installed}
                  trueText={health?.powerShell7Version ?? readyTxt}
                  falseText={missingTxt}
                />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("PS 5.1 保留", "Windows PS 5.1", "PS 5.1 維持")}</span>
                <BoolBadge
                  ok={!!health?.powerShell51InPath}
                  trueText={t("正常", "Intact", "正常")}
                  falseText={t("缺失", "Missing", "未検出")}
                />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <FolderKanban className="h-3.5 w-3.5 text-[#f9e2af]" />
              {t("用户目录重定向", "Known Folders", "ユーザーフォルダー")}
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("已到位目录", "At Target", "移行済み")}</span>
                <span className="font-semibold text-[#cdd6f4]">
                  {health ? `${health.foldersAtTarget} / ${health.foldersTotal}` : "-"}
                </span>
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("OneDrive 托管", "OneDrive Managed", "OneDrive 管理")}</span>
                <span className="text-[#a6adc8]">{health?.foldersOneDriveCount ?? 0}</span>
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Languages className="h-3.5 w-3.5 text-[#f5c2e7]" />
              {t("系统语言与区域", "System Language & Locale", "システム言語と地域")}
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("中文包 / 输入法", "zh-CN Pack / IME", "中国語パック / IME")}</span>
                <BoolBadge
                  ok={!!(health?.zhCnPackInstalled && health?.chineseImeReady)}
                  trueText={readyTxt}
                  falseText={
                    health?.chineseImeReady
                      ? t("仅输入法", "IME Only", "IME のみ")
                      : t("未添加", "Not added", "未追加")
                  }
                />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("系统界面 / GBK", "Display UI / GBK", "表示言語 / GBK")}</span>
                <BoolBadge
                  ok={!!health?.nonUnicodeZhCn}
                  trueText={`zh-CN (${health?.currentDisplayLanguage ?? "-"})`}
                  falseText={`Non-zh (${health?.currentDisplayLanguage ?? "-"})`}
                />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Terminal className="h-3.5 w-3.5 text-[#a6e3a1]" />
              {t("终端基础组件", "Core Terminal Tools", "ターミナル基盤")}
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">Windows Terminal</span>
                <BoolBadge ok={!!health?.windowsTerminalInstalled} trueText={readyTxt} falseText={missingTxt} />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">Git for Windows</span>
                <BoolBadge ok={!!health?.gitInstalled} trueText={readyTxt} falseText={missingTxt} />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Sparkles className="h-3.5 w-3.5 text-[#cba6f7]" />
              {t("内置终端美化状态", "Terminal Theme Status", "ターミナル美化状態")}
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("字体 (HKLM)", "Nerd Font (HKLM)", "フォント (HKLM)")}</span>
                <BoolBadge
                  ok={!!health?.nerdFontInstalledHklm}
                  trueText={t("已注册", "Registered", "登録済")}
                  falseText={t("未注册", "Not registered", "未登録")}
                />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">{t("内置配置 / 预设", "Configs / Preset", "設定 / プリセット")}</span>
                {health?.terminalConfigsDeployed ? (
                  <BoolBadge
                    ok={true}
                    trueText={`${readyTxt} (${health.currentPromptPreset})`}
                    falseText="-"
                  />
                ) : (
                  <span className="font-medium text-[#cba6f7]">
                    {health?.currentPromptPreset ?? "-"}
                  </span>
                )}
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 px-4 py-3 md:col-span-2 xl:col-span-3 flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Globe className="h-3.5 w-3.5 text-[#89dceb]" />
              {t("GitHub 网络解析", "GitHub DNS Resolution", "GitHub DNS 解決状態")}
            </div>
            <div className="text-xs leading-relaxed text-[#bac2de]">
              {health?.gitHubDnsDetail ?? t("等待体检...", "Checking...", "確認中...")}
            </div>
          </div>
        </div>
      </div>

      {/* Pipeline Reference */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/80 p-4">
        <div className="text-sm font-semibold text-[#cdd6f4]">
          {t(
            "一键全流程依赖顺序说明（仅执行上方已勾选模块）",
            "Pipeline Dependency Order (Only checked modules will run)",
            "一括実行の依存順序（選択されたモジュールのみ実行されます）",
          )}
        </div>
        <ol className="mt-2.5 space-y-1.5 text-xs leading-relaxed text-[#a6adc8]">
          <li>
            {t(
              "1. 用户目录重定向（先于 Profile 部署，确保 pwsh 的 $PROFILE 自动指向新文档目录）",
              "1. Known Folders Redirection (runs before $PROFILE resolution so PowerShell 7 profile lands in the new Documents folder)",
              "1. ユーザーフォルダー移行（pwsh の $PROFILE が新しいドキュメント先を自動参照するよう最初に実行）",
            )}
          </li>
          <li>
            {t(
              "2. 系统语言与区域（按需安装中/英/日语言包、输入法与防乱码区域；已有项自动跳过，中途绝不重启）",
              "2. System Language & Region (installs selected CN/EN/JP packs, IMEs & system locale without mid-run reboots)",
              "2. システム言語と地域（中・英・日の言語パック、IME、非 Unicode ロケールを途中再起動なしで適用）",
            )}
          </li>
          <li>
            {t(
              "3. 通用软件与前置运行时：PowerShell 7 最新稳定版、Windows Terminal、终端 CLI 工具（若勾选开发软件，自动提前就绪 Git 与 Node.js）",
              "3. General Software & Prerequisites: PowerShell 7 MSI, Windows Terminal, CLI tools (plus Git & Node.js first if Dev Software is checked)",
              "3. 一般ソフトと前提ツール：PowerShell 7 最新版、Windows Terminal、CLI ツール群（開発ソフト選択時は Git / Node.js を先行導入）",
            )}
          </li>
          <li>
            {t(
              "4. 内置终端美化编排（免外部仓库克隆）：机器级 HKLM 字体 → PS7 模块 → 写出内置 Profile 与主题 → Git Delta → WT 配色与默认切 PS7",
              "4. Built-in Terminal Beautification (zero git clone): HKLM Nerd Font → PS7 Modules → Embedded Profile & Themes → Git Delta → WT Settings",
              "4. 内蔵ターミナル美化（外部リポジトリ不要）：HKLM フォント → PS7 モジュール → 内蔵テーマ展開 → Git Delta → WT 設定マージ",
            )}
          </li>
          <li>
            {t(
              "5. 开发软件：安装软件清单中已勾选的其余开发 SDK 与工具（GitHub CLI / Rustup / MSVC / WebView2 / .NET 10 / Python 3.13 等）",
              "5. Developer Software: GitHub CLI, Rustup, VS 2022 C++ Build Tools (MSVC), WebView2, .NET 10 SDK, Python 3.13 + scientific pip bundle",
              "5. 開発ソフトウェア：GitHub CLI、Rustup、VS 2022 C++ Build Tools、WebView2、.NET 10 SDK、Python 3.13 + 科学計算ライブラリ群",
            )}
          </li>
          <li>
            {t(
              "6. AI 编程软件：在 PowerShell 7、Git、Node.js 与代理就绪后，自动检测并安装已勾选的 Antigravity CLI、OpenAI Codex CLI 与 Claude Code",
              "6. AI Coding Tools: Auto-detects and installs Antigravity CLI (agy), OpenAI Codex CLI, and Claude Code after prerequisites are ready",
              "6. AI コーディングツール：前提環境とプロキシの準備完了後に Antigravity CLI・OpenAI Codex CLI・Claude Code を自動導入",
            )}
          </li>
        </ol>
      </div>
    </div>
  );
}
