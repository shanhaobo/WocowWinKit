import { useState } from "react";
import {
  Download,
  RefreshCw,
  Save,
  Plus,
  Trash2,
  ChevronDown,
  ChevronRight,
  Layers,
} from "lucide-react";
import { localizeInstallStatus, localizeSoftwareItem, useI18n } from "../i18n";
import type {
  InstallStatus,
  SoftwareGroup,
  SoftwareInstallSource,
  SoftwareItemConfig,
  SoftwareStatusResult,
} from "../types";

interface Props {
  group: SoftwareGroup;
  items: SoftwareItemConfig[];
  statuses: Record<string, SoftwareStatusResult>;
  isBusy: boolean;
  onToggleSelect: (id: string, selected: boolean) => void;
  onSelectAllInGroup: () => void;
  onSelectPresetInGroup: () => void;
  onDetectGroup: () => void;
  onInstallSelectedInGroup: () => void;
  onInstallSingle: (item: SoftwareItemConfig) => void;
  onAddItem: (item: SoftwareItemConfig) => void;
  onRemoveItem: (id: string) => void;
  onSaveConfig: () => void;
}

function statusClass(status?: InstallStatus) {
  switch (status) {
    case "installed":
      return "text-[#a6e3a1]";
    case "upgradeNeeded":
      return "text-[#fab387]";
    case "installing":
      return "text-[#89b4fa]";
    case "failed":
      return "text-[#f38ba8]";
    case "notInstalled":
      return "text-[#f9e2af]";
    default:
      return "text-[#9399b2]";
  }
}

export function SoftwarePage({
  group,
  items,
  statuses,
  isBusy,
  onToggleSelect,
  onSelectAllInGroup,
  onSelectPresetInGroup,
  onDetectGroup,
  onInstallSelectedInGroup,
  onInstallSingle,
  onAddItem,
  onRemoveItem,
  onSaveConfig,
}: Props) {
  const { lang, t } = useI18n();
  const isDev = group === "dev";
  const [showAdd, setShowAdd] = useState(false);
  const [name, setName] = useState("");
  const [category, setCategory] = useState(isDev ? "开发工具" : "常用工具");
  const [source, setSource] = useState<SoftwareInstallSource>("Winget");
  const [wingetId, setWingetId] = useState("");
  const [wingetOverrideArgs, setWingetOverrideArgs] = useState("");
  const [customUrl, setCustomUrl] = useState("");
  const [detectCmd, setDetectCmd] = useState("");
  const [silentArgs, setSilentArgs] = useState("/S");
  const [pipPackagesText, setPipPackagesText] = useState("");
  const [description, setDescription] = useState("");

  function sourceDisplay(item: SoftwareItemConfig) {
    const pipCount = item.pipPackages?.filter((p) => p.trim().length > 0).length ?? 0;
    const pipSuffix =
      pipCount > 0
        ? t(` + pip (${pipCount} 库)`, ` + pip (${pipCount} pkgs)`, ` + pip (${pipCount} 個)`)
        : "";
    if (item.source === "PowerShell7Msi")
      return `${t("GitHub 最新稳定版 MSI / Winget", "GitHub Latest MSI / Winget", "GitHub 最新 MSI / Winget")}${pipSuffix}`;
    if (item.source === "Winget") {
      if (pipCount > 0) {
        return `winget: ${item.wingetId}${pipSuffix}`;
      }
      return item.wingetOverrideArgs?.trim()
        ? `winget: ${item.wingetId} ${t("(含工作负载参数)", "(with workload args)", "(ワークロード引数付)")}`
        : `winget: ${item.wingetId}`;
    }
    return `URL: ${item.customDownloadUrl}${pipSuffix}`;
  }

  function sourceTooltip(item: SoftwareItemConfig) {
    const parts = [sourceDisplay(item)];
    if (item.wingetOverrideArgs?.trim()) {
      parts.push(`--override "${item.wingetOverrideArgs.trim()}"`);
    }
    const pkgs = item.pipPackages?.map((p) => p.trim()).filter(Boolean) ?? [];
    if (pkgs.length > 0) {
      parts.push(`pip: ${pkgs.join(", ")}`);
    }
    return parts.join("\n");
  }

  const handleAdd = () => {
    if (!name.trim()) return;
    if (source === "Winget" && !wingetId.trim()) return;
    if (source === "CustomUrl" && !customUrl.trim()) return;

    const pipPackages = pipPackagesText
      .split(/[\s,，;]+/)
      .map((s) => s.trim())
      .filter(Boolean);

    onAddItem({
      id: Math.random().toString(16).slice(2, 10),
      name: name.trim(),
      group,
      category: category.trim() || (isDev ? "开发工具" : "常用工具"),
      description: description.trim(),
      source,
      wingetId: wingetId.trim(),
      wingetOverrideArgs: wingetOverrideArgs.trim(),
      customDownloadUrl: customUrl.trim(),
      silentArgs: silentArgs.trim() || "/S",
      detectCommand: detectCmd.trim(),
      pipPackages,
      isCoreDependency: false,
      isTerminalDependency: false,
      isSelected: true,
    });

    setName("");
    setWingetId("");
    setWingetOverrideArgs("");
    setCustomUrl("");
    setDetectCmd("");
    setPipPackagesText("");
    setDescription("");
  };

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {isDev
            ? t(
                "开发软件（Tauri v2 / Git / Python / SDK）",
                "Developer Software (Tauri v2 / Git / Python / SDKs)",
                "開発ソフトウェア (Tauri v2 / Git / Python / SDK)",
              )
            : t(
                "通用软件（终端与日常 CLI）",
                "General Software (Terminal & Daily CLI)",
                "一般ソフトウェア (ターミナル・日常 CLI)",
              )}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {isDev
            ? t(
                "集中管理 Git、GitHub CLI (gh)、Node.js LTS、Rustup、VS 2022 C++ Build Tools (MSVC)、WebView2、.NET 10 SDK 与 Python 3.13（自动预装常用科学计算与图像库）。",
                "Manage Git, GitHub CLI, Node.js LTS, Rustup, VS 2022 C++ Build Tools (MSVC), WebView2, .NET 10 SDK, and Python 3.13 with scientific/imaging pip packages.",
                "Git、GitHub CLI、Node.js LTS、Rustup、VS 2022 C++ Build Tools、WebView2、.NET 10 SDK、Python 3.13（科学計算・画像ライブラリ付）を一括管理します。",
              )
            : t(
                "预置 PowerShell 7 最新稳定版、Windows Terminal 及现代终端效率 CLI 工具；支持按需自由增删并持久化到 wocow-config.json。",
                "Preconfigured with PowerShell 7 latest MSI, Windows Terminal, and modern CLI utilities; freely add or remove items saved in wocow-config.json.",
                "PowerShell 7 最新版、Windows Terminal、モダン CLI ツールを収録。自由に追加・削除でき wocow-config.json に保存されます。",
              )}
        </p>
      </div>

      {/* Toolbar */}
      <div className="flex flex-wrap items-center gap-2">
        <button
          disabled={isBusy}
          onClick={onInstallSelectedInGroup}
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#89b4fa] px-4 py-2 text-sm font-semibold text-[#11111b] transition hover:brightness-110 disabled:opacity-50"
        >
          <Download className="h-4 w-4" />
          {t("安装本页已勾选", "Install Selected", "選択項目をインストール")}
        </button>
        <button
          disabled={isBusy}
          onClick={onDetectGroup}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RefreshCw className="h-4 w-4" />
          {t("刷新检测", "Detect Status", "状態を再検出")}
        </button>
        <button
          onClick={onSelectAllInGroup}
          className="rounded-xl border border-[#45475a] bg-[#313244]/50 px-3 py-2 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
        >
          {t("全选本页", "Select All", "すべて選択")}
        </button>
        <button
          onClick={onSelectPresetInGroup}
          className="inline-flex items-center gap-1 rounded-xl border border-[#cba6f7]/35 bg-[#cba6f7]/10 px-3 py-2 text-xs font-medium text-[#cba6f7] hover:bg-[#cba6f7]/20"
        >
          <Layers className="h-3.5 w-3.5" />
          {isDev
            ? t("仅选 Tauri v2 套件", "Tauri v2 Suite Only", "Tauri v2 セットのみ選択")
            : t("仅选核心基础", "Core Base Only", "コア基盤のみ選択")}
        </button>
        <button
          onClick={onSaveConfig}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Save className="h-4 w-4" />
          {t("保存配置", "Save", "保存")}
        </button>
      </div>

      {/* Collapsible Add Form */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/90">
        <button
          onClick={() => setShowAdd(!showAdd)}
          className="flex w-full items-center justify-between px-4 py-2.5 text-sm font-medium text-[#cdd6f4] hover:bg-[#313244]/30"
        >
          <span className="inline-flex items-center gap-2">
            {showAdd ? <ChevronDown className="h-4 w-4" /> : <ChevronRight className="h-4 w-4" />}
            {isDev
              ? t("添加自定义开发软件到本页", "Add Custom Developer Software", "カスタム開発ソフトを追加")
              : t("添加自定义通用软件到本页", "Add Custom General Software", "カスタム一般ソフトを追加")}
          </span>
          <span className="text-xs text-[#9399b2]">
            {t(`本页共 ${items.length} 项`, `${items.length} items`, `全 ${items.length} 件`)}
          </span>
        </button>

        {showAdd && (
          <div className="grid grid-cols-1 gap-2.5 border-t border-[#313244] p-4 md:grid-cols-3">
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder={t("软件名称 *（如 VS Code）", "Software Name * (e.g. VS Code)", "ソフト名 *（例: VS Code）")}
              className="rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              placeholder={t("分类", "Category", "カテゴリ")}
              className="rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <select
              value={source}
              onChange={(e) => setSource(e.target.value as SoftwareInstallSource)}
              className="rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            >
              <option value="Winget">Winget</option>
              <option value="CustomUrl">CustomUrl</option>
              <option value="PowerShell7Msi">PowerShell7Msi</option>
            </select>

            <input
              value={wingetId}
              onChange={(e) => setWingetId(e.target.value)}
              placeholder={t("Winget ID（如 Microsoft.VisualStudioCode）", "Winget ID (e.g. Microsoft.VisualStudioCode)", "Winget ID（例: Microsoft.VisualStudioCode）")}
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={wingetOverrideArgs}
              onChange={(e) => setWingetOverrideArgs(e.target.value)}
              placeholder={t("Winget --override 参数（可选）", "Winget --override args (optional)", "Winget --override 引数（任意）")}
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={customUrl}
              onChange={(e) => setCustomUrl(e.target.value)}
              placeholder={t("下载直链（CustomUrl 必填）", "Direct Download URL (for CustomUrl)", "直接ダウンロード URL (CustomUrl 用)")}
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />

            {isDev && (
              <input
                value={pipPackagesText}
                onChange={(e) => setPipPackagesText(e.target.value)}
                placeholder={t(
                  "pip 附加库（可选，逗号或空格分隔，如 numpy, pillow, pandas）",
                  "Extra pip packages (optional, comma/space separated, e.g. numpy, pillow)",
                  "追加 pip パッケージ（任意・カンマまたは空白区切り、例: numpy, pillow）",
                )}
                className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa] md:col-span-3"
              />
            )}

            <div className="grid grid-cols-2 gap-2">
              <input
                value={detectCmd}
                onChange={(e) => setDetectCmd(e.target.value)}
                placeholder={t("检测命令(可选)", "Detect cmd (optional)", "検出コマンド(任意)")}
                className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-2.5 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              />
              <input
                value={silentArgs}
                onChange={(e) => setSilentArgs(e.target.value)}
                placeholder={t("静默参数 /S", "Silent args /S", "サイレント引数 /S")}
                className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-2.5 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              />
            </div>

            <div className="flex gap-2 md:col-span-2">
              <input
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder={t("简要备注说明（可选）", "Short description (optional)", "簡単な説明（任意）")}
                className="flex-1 rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              />
              <button
                onClick={handleAdd}
                className="inline-flex items-center gap-1 rounded-lg bg-[#89b4fa] px-4 py-1.5 text-xs font-semibold text-[#11111b] hover:brightness-110"
              >
                <Plus className="h-3.5 w-3.5" />
                {t("添加到本页", "Add Item", "追加")}
              </button>
            </div>
          </div>
        )}
      </div>

      {/* Software Table */}
      <div className="min-h-0 flex-1 overflow-auto rounded-xl border border-[#313244] bg-[#181825]/85">
        <table className="w-full border-collapse text-left text-xs">
          <thead className="sticky top-0 z-10 bg-[#1e1e2e] text-[#a6adc8]">
            <tr className="border-b border-[#313244]">
              <th className="w-10 px-3 py-2.5 text-center font-medium">{t("启用", "On", "選択")}</th>
              <th className="px-3 py-2.5 font-medium">{t("软件名称", "Software", "ソフトウェア名")}</th>
              <th className="px-3 py-2.5 font-medium">{t("分类", "Category", "カテゴリ")}</th>
              <th className="px-3 py-2.5 font-medium">{t("安装来源", "Source", "インストール元")}</th>
              <th className="px-3 py-2.5 font-medium">{t("状态", "Status", "状態")}</th>
              <th className="w-28 px-3 py-2.5 text-right font-medium">{t("操作", "Actions", "操作")}</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#313244]/60">
            {items.map((item) => {
              const st = statuses[item.id];
              const loc = localizeSoftwareItem(
                lang,
                item.id,
                item.name,
                item.category,
                item.description,
              );
              const statusTxt = localizeInstallStatus(
                lang,
                st?.status,
                st?.installedVersion,
                st?.statusMessage,
              );
              return (
                <tr key={item.id} className="hover:bg-[#313244]/30">
                  <td className="px-3 py-2.5 text-center">
                    <input
                      type="checkbox"
                      checked={item.isSelected}
                      onChange={(e) => onToggleSelect(item.id, e.target.checked)}
                      className="h-4 w-4 accent-[#89b4fa]"
                    />
                  </td>
                  <td className="px-3 py-2.5">
                    <div className="font-medium text-[#cdd6f4]">{loc.name}</div>
                    {loc.description && (
                      <div
                        className="max-w-[300px] truncate text-[11px] text-[#7f849c]"
                        title={loc.description}
                      >
                        {loc.description}
                      </div>
                    )}
                  </td>
                  <td className="whitespace-nowrap px-3 py-2.5">
                    <span
                      className={`rounded-md px-2 py-0.5 text-[11px] ${
                        item.category.includes("Tauri")
                          ? "bg-[#cba6f7]/15 text-[#cba6f7]"
                          : item.category.includes("Python")
                            ? "bg-[#94e2d5]/15 text-[#94e2d5]"
                            : "bg-[#313244]/80 text-[#bac2de]"
                      }`}
                    >
                      {loc.category}
                    </span>
                  </td>
                  <td
                    className="font-mono-code max-w-[240px] truncate px-3 py-2.5 text-[#a6adc8]"
                    title={sourceTooltip(item)}
                  >
                    {sourceDisplay(item)}
                  </td>
                  <td
                    className={`max-w-[220px] truncate px-3 py-2.5 font-medium ${statusClass(st?.status)}`}
                    title={statusTxt}
                  >
                    {statusTxt}
                  </td>
                  <td className="whitespace-nowrap px-3 py-2.5 text-right">
                    <div className="inline-flex items-center gap-1.5">
                      <button
                        disabled={isBusy}
                        onClick={() => onInstallSingle(item)}
                        className="rounded-lg bg-[#313244] px-2.5 py-1 text-[11px] font-medium text-[#cdd6f4] hover:bg-[#89b4fa] hover:text-[#11111b] disabled:opacity-50"
                      >
                        {st?.status === "upgradeNeeded"
                          ? t("补装", "Repair", "補完")
                          : t("安装", "Install", "導入")}
                      </button>
                      <button
                        disabled={isBusy}
                        onClick={() => onRemoveItem(item.id)}
                        className="rounded-lg bg-[#313244]/60 p-1 text-[#a6adc8] hover:bg-[#f38ba8]/20 hover:text-[#f38ba8] disabled:opacity-50"
                        title={t("移除", "Remove", "削除")}
                      >
                        <Trash2 className="h-3.5 w-3.5" />
                      </button>
                    </div>
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
      </div>
    </div>
  );
}
