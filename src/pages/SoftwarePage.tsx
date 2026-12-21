import { useState } from "react";
import {
  Download,
  RefreshCw,
  Save,
  Plus,
  Trash2,
  ChevronDown,
  ChevronRight,
} from "lucide-react";
import type {
  InstallStatus,
  SoftwareInstallSource,
  SoftwareItemConfig,
  SoftwareStatusResult,
} from "../types";

interface Props {
  items: SoftwareItemConfig[];
  statuses: Record<string, SoftwareStatusResult>;
  isBusy: boolean;
  onToggleSelect: (id: string, selected: boolean) => void;
  onSelectAll: () => void;
  onSelectCoreOnly: () => void;
  onDetectAll: () => void;
  onInstallSelected: () => void;
  onInstallSingle: (item: SoftwareItemConfig) => void;
  onAddItem: (item: SoftwareItemConfig) => void;
  onRemoveItem: (id: string) => void;
  onSaveConfig: () => void;
}

function sourceDisplay(item: SoftwareItemConfig) {
  if (item.source === "PowerShell7Msi") return "GitHub 最新稳定版 MSI / Winget";
  if (item.source === "Winget") return `winget: ${item.wingetId}`;
  return `URL: ${item.customDownloadUrl}`;
}

function statusClass(status?: InstallStatus) {
  switch (status) {
    case "installed":
      return "text-[#a6e3a1]";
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
  items,
  statuses,
  isBusy,
  onToggleSelect,
  onSelectAll,
  onSelectCoreOnly,
  onDetectAll,
  onInstallSelected,
  onInstallSingle,
  onAddItem,
  onRemoveItem,
  onSaveConfig,
}: Props) {
  const [showAdd, setShowAdd] = useState(false);
  const [name, setName] = useState("");
  const [category, setCategory] = useState("常用工具");
  const [source, setSource] = useState<SoftwareInstallSource>("Winget");
  const [wingetId, setWingetId] = useState("");
  const [customUrl, setCustomUrl] = useState("");
  const [detectCmd, setDetectCmd] = useState("");
  const [silentArgs, setSilentArgs] = useState("/S");
  const [description, setDescription] = useState("");

  const handleAdd = () => {
    if (!name.trim()) return;
    if (source === "Winget" && !wingetId.trim()) return;
    if (source === "CustomUrl" && !customUrl.trim()) return;

    onAddItem({
      id: Math.random().toString(16).slice(2, 10),
      name: name.trim(),
      category: category.trim() || "自定义软件",
      description: description.trim(),
      source,
      wingetId: wingetId.trim(),
      customDownloadUrl: customUrl.trim(),
      silentArgs: silentArgs.trim() || "/S",
      detectCommand: detectCmd.trim(),
      isCoreDependency: false,
      isTerminalDependency: false,
      isSelected: true,
    });

    setName("");
    setWingetId("");
    setCustomUrl("");
    setDetectCmd("");
    setDescription("");
  };

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          软件清单管理（JSON 可扩展）
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          预置 PowerShell 7 最新稳定版、Windows Terminal、Git、GitHub CLI (gh) 及终端美化所需 CLI 工具；可随时添加自定义 winget 或直链安装包并保存到便携配置。
        </p>
      </div>

      {/* Toolbar */}
      <div className="flex flex-wrap items-center gap-2">
        <button
          disabled={isBusy}
          onClick={onInstallSelected}
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#89b4fa] px-4 py-2 text-sm font-semibold text-[#11111b] transition hover:brightness-110 disabled:opacity-50"
        >
          <Download className="h-4 w-4" />
          安装已勾选软件
        </button>
        <button
          disabled={isBusy}
          onClick={onDetectAll}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RefreshCw className="h-4 w-4" />
          刷新检测
        </button>
        <button
          onClick={onSelectAll}
          className="rounded-xl border border-[#45475a] bg-[#313244]/50 px-3 py-2 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
        >
          全选
        </button>
        <button
          onClick={onSelectCoreOnly}
          className="rounded-xl border border-[#45475a] bg-[#313244]/50 px-3 py-2 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
        >
          仅选核心基础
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
            添加自定义软件到清单
          </span>
          <span className="text-xs text-[#9399b2]">共 {items.length} 项</span>
        </button>

        {showAdd && (
          <div className="grid grid-cols-1 gap-2.5 border-t border-[#313244] p-4 md:grid-cols-3">
            <input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="软件名称 *（如 VS Code）"
              className="rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
            <input
              value={category}
              onChange={(e) => setCategory(e.target.value)}
              placeholder="分类（开发工具 / 常用工具）"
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
              value={customUrl}
              onChange={(e) => setCustomUrl(e.target.value)}
              placeholder="下载直链（CustomUrl 必填）"
              className="font-mono-code rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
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

            <div className="flex gap-2 md:col-span-3">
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
                添加到清单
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
                      <div className="max-w-[260px] truncate text-[11px] text-[#7f849c]" title={item.description}>
                        {item.description}
                      </div>
                    )}
                  </td>
                  <td className="whitespace-nowrap px-3 py-2.5">
                    <span className="rounded-md bg-[#313244]/80 px-2 py-0.5 text-[11px] text-[#bac2de]">
                      {item.category}
                    </span>
                  </td>
                  <td className="font-mono-code max-w-[240px] truncate px-3 py-2.5 text-[#a6adc8]" title={sourceDisplay(item)}>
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
                        安装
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
