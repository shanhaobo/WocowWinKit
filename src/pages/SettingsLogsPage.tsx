import { Globe, Save, FolderUp, FolderDown, FolderOpen, Copy, Trash2 } from "lucide-react";
import { useI18n } from "../i18n";
import type { LogEntry, NetworkSettingsConfig } from "../types";

interface Props {
  network: NetworkSettingsConfig;
  logs: LogEntry[];
  onChangeNetwork: (next: NetworkSettingsConfig) => void;
  onTestDns: () => void;
  onSaveConfig: () => void;
  onImportConfig: () => void;
  onExportConfig: () => void;
  onOpenBackups: () => void;
  onOpenLogs: () => void;
  onCopyLogs: () => void;
  onClearLogs: () => void;
}

function logColor(level: string) {
  switch (level) {
    case "Success":
      return "text-[#a6e3a1]";
    case "Warning":
      return "text-[#f9e2af]";
    case "Error":
      return "text-[#f38ba8]";
    default:
      return "text-[#cdd6f4]";
  }
}

export function SettingsLogsPage({
  network,
  logs,
  onChangeNetwork,
  onTestDns,
  onSaveConfig,
  onImportConfig,
  onExportConfig,
  onOpenBackups,
  onOpenLogs,
  onCopyLogs,
  onClearLogs,
}: Props) {
  const { t } = useI18n();

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {t(
            "网络代理、便携配置与运行日志",
            "Network Proxy, Portable Config & Logs",
            "ネットワークプロキシ・設定管理・実行ログ",
          )}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {t(
            "配置网络代理或 GitHub 镜像前缀、管理绿色便携配置文件 (wocow-config.json) 并查看实时执行日志。",
            "Configure HTTP/SOCKS proxy or GitHub mirror prefix, import/export portable wocow-config.json, and inspect live logs.",
            "HTTP/SOCKS プロキシや GitHub ミラーの設定、ポータブル設定ファイル (wocow-config.json) の入出力、リアルタイムログの確認。",
          )}
        </p>
      </div>

      {/* Network & Config Card */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
        <div className="flex flex-wrap items-center gap-3">
          <label className="inline-flex w-44 cursor-pointer items-center gap-2 text-xs text-[#cdd6f4]">
            <input
              type="checkbox"
              checked={network.enableProxy}
              onChange={(e) => onChangeNetwork({ ...network, enableProxy: e.target.checked })}
              className="h-4 w-4 accent-[#89b4fa]"
            />
            {t("启用 HTTP/SOCKS 代理", "Enable HTTP/SOCKS Proxy", "HTTP/SOCKS プロキシ有効")}
          </label>
          <input
            type="text"
            value={network.proxyUrl}
            onChange={(e) => onChangeNetwork({ ...network, proxyUrl: e.target.value })}
            placeholder={t(
              "例如 http://127.0.0.1:7890（同步透传给 winget / PowerShell / GitHub 下载）",
              "e.g. http://127.0.0.1:7890 (forwarded to winget / PowerShell / GitHub downloads)",
              "例: http://127.0.0.1:7890（winget / PowerShell / GitHub 取得に自動適用）",
            )}
            className="font-mono-code flex-1 min-w-[240px] rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
          />
          <button
            onClick={onTestDns}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3.5 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <Globe className="h-3.5 w-3.5" />
            {t("检测 GitHub DNS 劫持", "Check GitHub DNS", "GitHub DNS 診断")}
          </button>
        </div>

        <div className="flex flex-wrap items-center gap-3">
          <span className="w-44 text-xs text-[#a6adc8]">
            {t("GitHub 镜像前缀:", "GitHub Mirror Prefix:", "GitHub ミラー接頭辞:")}
          </span>
          <input
            type="text"
            value={network.gitHubMirrorPrefix}
            onChange={(e) =>
              onChangeNetwork({ ...network, gitHubMirrorPrefix: e.target.value })
            }
            placeholder={t(
              "留空直连；如 https://ghfast.top/ （作用于 PowerShell 7 MSI / Nerd Font 下载）",
              "Leave blank for direct connection; e.g. https://ghfast.top/",
              "空欄で直接接続（例: https://ghfast.top/）",
            )}
            className="font-mono-code flex-1 min-w-[240px] rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
          />
        </div>

        <div className="flex flex-wrap items-center gap-2 pt-1">
          <button
            onClick={onSaveConfig}
            className="inline-flex items-center gap-1.5 rounded-lg bg-[#89b4fa] px-3.5 py-1.5 text-xs font-semibold text-[#11111b] hover:brightness-110"
          >
            <Save className="h-3.5 w-3.5" />
            {t("保存配置", "Save Config", "設定を保存")}
          </button>
          <button
            onClick={onImportConfig}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <FolderDown className="h-3.5 w-3.5" />
            {t("导入配置...", "Import...", "インポート...")}
          </button>
          <button
            onClick={onExportConfig}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <FolderUp className="h-3.5 w-3.5" />
            {t("导出配置...", "Export...", "エクスポート...")}
          </button>
          <button
            onClick={onOpenBackups}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/50 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <FolderOpen className="h-3.5 w-3.5" />
            {t("打开备份目录", "Open Backups", "バックアップを開く")}
          </button>
          <button
            onClick={onOpenLogs}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/50 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <FolderOpen className="h-3.5 w-3.5" />
            {t("打开日志目录", "Open Logs", "ログフォルダーを開く")}
          </button>
        </div>
      </div>

      {/* Logs Header */}
      <div className="flex items-center justify-between">
        <span className="text-sm font-semibold text-[#cdd6f4]">
          {t(
            `实时执行日志（${logs.length} 条）`,
            `Live Execution Logs (${logs.length})`,
            `リアルタイム実行ログ (${logs.length} 件)`,
          )}
        </span>
        <div className="flex items-center gap-2">
          <button
            onClick={onCopyLogs}
            className="inline-flex items-center gap-1 rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <Copy className="h-3.5 w-3.5" />
            {t("复制全部", "Copy All", "すべてコピー")}
          </button>
          <button
            onClick={onClearLogs}
            className="inline-flex items-center gap-1 rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1 text-xs text-[#cdd6f4] hover:bg-[#f38ba8]/20 hover:text-[#f38ba8]"
          >
            <Trash2 className="h-3.5 w-3.5" />
            {t("清空", "Clear", "クリア")}
          </button>
        </div>
      </div>

      {/* Log Console */}
      <div className="font-mono-code min-h-0 flex-1 overflow-auto rounded-xl border border-[#313244] bg-[#0d0d16] p-3 text-xs leading-relaxed">
        {logs.length === 0 ? (
          <div className="text-[#6c7086]">
            {t("暂无日志输出...", "No logs yet...", "ログはまだありません...")}
          </div>
        ) : (
          logs.map((entry, idx) => (
            <div key={idx} className={`whitespace-pre ${logColor(entry.level)}`}>
              {entry.formatted}
            </div>
          ))
        )}
      </div>
    </div>
  );
}
