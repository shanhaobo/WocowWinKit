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

function sourceDisplay(item: SoftwareItemConfig) {
  const pipCount = item.pipPackages?.filter((p) => p.trim().length > 0).length ?? 0;
  const pipSuffix = pipCount > 0 ? ` + pip (${pipCount} 库)` : "";
  if (item.source === "PowerShell7Msi") return `GitHub 最新稳定版 MSI / Winget${pipSuffix}`;
  if (item.source === "Winget") {
    if (pipCount > 0) {
      return `winget: ${item.wingetId}${pipSuffix}`;
    }
    return item.wingetOverrideArgs?.trim()
      ? `winget: ${item.wingetId} (含工作负载参数)`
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
    parts.push(`pip 预装库: ${pkgs.join(", ")}`);
  }
  return parts.join("\n");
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
          {isDev ? "开发软件（Tauri v2 / Git / Python / SDK）" : "通用软件（终端与日常 CLI）"}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {isDev
            ? "集中管理 Git、GitHub CLI (gh)、Node.js LTS、Rustup、VS 2022 C++ Build Tools (MSVC)、WebView2、.NET 10 SDK 与 Python 3.13（自动预装 numpy / pillow / pandas / scipy / matplotlib / requests / tqdm / pyyaml / openpyxl）。"
            : "预置 PowerShell 7 最新稳定版、Windows Terminal 及现代终端效率 CLI 工具；支持按需自由增删并持久化到 wocow-config.json。"}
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
          安装本页已勾选
        </button>
        <button
          disabled={isBusy}
          onClick={onDetectGroup}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RefreshCw className="h-4 w-4" />
          刷新检测
        </button>
        <button
          onClick={onSelectAllInGroup}
          className="rounded-xl border border-[#45475a] bg-[#313244]/50 px-3 py-2 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
        >
          全选本页
        </button>
        <button
          onClick={onSelectPresetInGroup}
          className="inline-flex items-center gap-1 rounded-xl border border-[#cba6f7]/35 bg-[#cba6f7]/10 px-3 py-2 text-xs font-medium text-[#cba6f7] hover:bg-[#cba6f7]/20"
        >
          <Layers className="h-3.5 w-3.5" />
          {isDev ? "仅选 Tauri v2 套件" : "仅选核心基础"}
        </button>
        <button
          onClick={onSaveConfig}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Save className="h-4 w-4" />
          保存配置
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
            {isDev ? "添加自定义开发软件到本页" : "添加自定义通用软件到本页"}
          </span>
          <span className="text-xs text-[#9399b2]">本页共 {items.length} 项</span>
        </button>

        {showAdd && (
          <div className="grid grid-cols-1 gap-2.5 border-t border-[#313244] p-4 md:grid-cols-3">
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder={isDev ? "软件名称 *（如 VS Code）" : "软件名称 *（如 7-Zip）"}
              className="rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              placeholder={isDev ? "分类（IDE / Tauri v2 开发 / SDK）" : "分类（常用工具 / 系统效率）"}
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
              placeholder="Winget ID（如 Microsoft.VisualStudioCode）"
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={wingetOverrideArgs}
              onChange={(e) => setWingetOverrideArgs(e.target.value)}
              placeholder="Winget --override 参数（可选，如工作负载参数）"
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={customUrl}
              onChange={(e) => setCustomUrl(e.target.value)}
              placeholder="下载直链（CustomUrl 必填）"
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />

            {isDev && (
              <input
                value={pipPackagesText}
                onChange={(e) => setPipPackagesText(e.target.value)}
                placeholder="pip 附加库（可选，逗号或空格分隔，如 numpy, pillow, pandas）"
                className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa] md:col-span-3"
              />
            )}

            <div className="grid grid-cols-2 gap-2">
              <input
                value={detectCmd}
                onChange={(e) => setDetectCmd(e.target.value)}
                placeholder="检测命令(可选)"
                className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-2.5 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              />
              <input
                value={silentArgs}
                onChange={(e) => setSilentArgs(e.target.value)}
                placeholder="静默参数 /S"
                className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-2.5 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              />
            </div>

            <div className="flex gap-2 md:col-span-2">
              <input
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="简要备注说明（可选）"
                className="flex-1 rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              />
              <button
                onClick={handleAdd}
                className="inline-flex items-center gap-1 rounded-lg bg-[#89b4fa] px-4 py-1.5 text-xs font-semibold text-[#11111b] hover:brightness-110"
              >
                <Plus className="h-3.5 w-3.5" />
                添加到本页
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
              <th className="w-10 px-3 py-2.5 text-center font-medium">启用</th>
              <th className="px-3 py-2.5 font-medium">软件名称</th>
              <th className="px-3 py-2.5 font-medium">分类</th>
              <th className="px-3 py-2.5 font-medium">安装来源</th>
              <th className="px-3 py-2.5 font-medium">状态</th>
              <th className="w-28 px-3 py-2.5 text-right font-medium">操作</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#313244]/60">
            {items.map((item) => {
              const st = statuses[item.id];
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
                    <div className="font-medium text-[#cdd6f4]">{item.name}</div>
                    {item.description && (
                      <div
                        className="max-w-[300px] truncate text-[11px] text-[#7f849c]"
                        title={item.description}
                      >
                        {item.description}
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
                      {item.category}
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
                    title={st?.statusMessage ?? "未检测"}
                  >
                    {st?.statusMessage ?? "未检测"}
                  </td>
                  <td className="whitespace-nowrap px-3 py-2.5 text-right">
                    <div className="inline-flex items-center gap-1.5">
                      <button
                        disabled={isBusy}
                        onClick={() => onInstallSingle(item)}
                        className="rounded-lg bg-[#313244] px-2.5 py-1 text-[11px] font-medium text-[#cdd6f4] hover:bg-[#89b4fa] hover:text-[#11111b] disabled:opacity-50"
                      >
                        {st?.status === "upgradeNeeded" ? "补装" : "安装"}
                      </button>
                      <button
                        disabled={isBusy}
                        onClick={() => onRemoveItem(item.id)}
                        className="rounded-lg bg-[#313244]/60 p-1 text-[#a6adc8] hover:bg-[#f38ba8]/20 hover:text-[#f38ba8] disabled:opacity-50"
                        title="移除"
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
