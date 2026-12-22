import {
  Download,
  RefreshCw,
  Copy,
  RotateCcw,
  Save,
  Play,
  TerminalSquare,
  Info,
} from "lucide-react";
import { localizeAiCliDesc, localizeInstallStatus, useI18n } from "../i18n";
import type { AiCliItemConfig, AiCliStatusResult, InstallStatus } from "../types";

interface Props {
  items: AiCliItemConfig[];
  statuses: Record<string, AiCliStatusResult>;
  isBusy: boolean;
  onChangeItem: (id: string, patch: Partial<AiCliItemConfig>) => void;
  onDetectAll: () => void;
  onInstallSelected: () => void;
  onInstallSingle: (item: AiCliItemConfig) => void;
  onOpenInTerminal: (item: AiCliItemConfig) => void;
  onCopyText: (text: string, label: string) => void;
  onCopyAll: () => void;
  onResetDefaults: () => void;
  onSaveConfig: () => void;
}

function statusBadgeClass(status?: InstallStatus) {
  switch (status) {
    case "installed":
      return "border-[#a6e3a1]/30 bg-[#a6e3a1]/10 text-[#a6e3a1]";
    case "installing":
      return "border-[#89b4fa]/30 bg-[#89b4fa]/10 text-[#89b4fa]";
    case "failed":
      return "border-[#f38ba8]/30 bg-[#f38ba8]/10 text-[#f38ba8]";
    case "notInstalled":
      return "border-[#45475a] bg-[#313244]/60 text-[#a6adc8]";
    default:
      return "border-[#45475a] bg-[#313244]/40 text-[#9399b2]";
  }
}

export function AiCliPage({
  items,
  statuses,
  isBusy,
  onChangeItem,
  onDetectAll,
  onInstallSelected,
  onInstallSingle,
  onOpenInTerminal,
  onCopyText,
  onCopyAll,
  onResetDefaults,
  onSaveConfig,
}: Props) {
  const { lang, t } = useI18n();

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {t(
            "AI 软件（PowerShell 安装命令）",
            "AI Coding Tools (PowerShell Installers)",
            "AI コーディングツール (PowerShell 導入)",
          )}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {t(
            "集中管理 Antigravity CLI (agy)、OpenAI Codex CLI (codex) 与 Claude Code (claude) 的官方 PowerShell 安装命令：支持一键复制、后台执行或弹出终端运行，自动透传代理设置。",
            "Manage official PowerShell installers for Antigravity CLI (agy), OpenAI Codex CLI (codex), and Claude Code (claude) with automatic HTTP/HTTPS proxy forwarding.",
            "Antigravity CLI (agy)・OpenAI Codex CLI (codex)・Claude Code (claude) の公式 PowerShell 導入コマンドを一括管理（プロキシ自動適用）。",
          )}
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
          {t("一键安装已勾选", "Install Selected", "選択項目を一括導入")}
        </button>
        <button
          disabled={isBusy}
          onClick={onDetectAll}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RefreshCw className="h-4 w-4" />
          {t("刷新状态检测", "Detect Status", "状態を再検出")}
        </button>
        <button
          onClick={onCopyAll}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Copy className="h-4 w-4" />
          {t("复制全部命令", "Copy All Commands", "全コマンドをコピー")}
        </button>
        <button
          disabled={isBusy}
          onClick={onResetDefaults}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/50 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RotateCcw className="h-4 w-4" />
          {t("恢复默认命令", "Reset Defaults", "既定に戻す")}
        </button>
        <button
          onClick={onSaveConfig}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Save className="h-4 w-4" />
          {t("保存配置", "Save", "保存")}
        </button>
      </div>

      {/* Info Banner */}
      <div className="flex items-start gap-2.5 rounded-xl border border-[#89b4fa]/25 bg-[#89b4fa]/10 px-3.5 py-2.5 text-xs text-[#bac2de]">
        <Info className="mt-0.5 h-4 w-4 shrink-0 text-[#89b4fa]" />
        <span>
          {t(
            "优先使用 PowerShell 7 (pwsh.exe) 并自动应用「网络、配置与日志」中的代理设置；如希望查看完整交互式输出，可点击「终端窗口运行」。安装完成后请重新打开终端以刷新 PATH。",
            "Prefers PowerShell 7 (pwsh.exe) and forwards proxy settings automatically. Click 'Run in Terminal' for an interactive window; reopen your terminal afterwards to refresh PATH.",
            "PowerShell 7 (pwsh.exe) を優先使用し、プロキシ設定を自動引き継ぎます。対話出力を確認したい場合は「外部ターミナルで実行」を選択してください。",
          )}
        </span>
      </div>

      {/* Scrollable Cards */}
      <div className="min-h-0 flex-1 overflow-y-auto pr-2 space-y-3 pb-2">
        {items.map((item) => {
          const st = statuses[item.id];
          const hasAlt = Boolean(item.alternativeCommand?.trim());
          const statusTxt = localizeInstallStatus(
            lang,
            st?.status,
            st?.installedVersion,
            st?.statusMessage,
          );
          return (
            <div
              key={item.id}
              className="rounded-2xl border border-[#313244] bg-[#181825]/95 p-4 transition hover:border-[#45475a]"
            >
              {/* Card Header */}
              <div className="flex flex-wrap items-start justify-between gap-3">
                <div className="flex items-start gap-3">
                  <input
                    type="checkbox"
                    checked={item.isSelected}
                    onChange={(e) => onChangeItem(item.id, { isSelected: e.target.checked })}
                    className="mt-1 h-4 w-4 accent-[#89b4fa]"
                  />
                  <div>
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-base font-semibold text-[#cdd6f4]">{item.name}</span>
                      <span className="rounded-md bg-[#313244] px-2 py-0.5 text-[11px] font-medium text-[#cba6f7]">
                        {item.vendor}
                      </span>
                    </div>
                    <p className="mt-1 text-xs text-[#a6adc8]">
                      {localizeAiCliDesc(lang, item.id, item.description)}
                    </p>
                  </div>
                </div>

                <span
                  className={`rounded-full border px-3 py-1 text-xs font-medium ${statusBadgeClass(st?.status)}`}
                  title={statusTxt}
                >
                  {statusTxt}
                </span>
              </div>

              {/* Primary PowerShell Command */}
              <div className="mt-3.5 flex flex-wrap items-center gap-2.5 pl-7">
                <span className="w-28 shrink-0 text-xs text-[#a6adc8]">
                  {t("PowerShell 命令:", "PS Command:", "PS コマンド:")}
                </span>
                <input
                  type="text"
                  value={item.powerShellInstallCommand}
                  onChange={(e) =>
                    onChangeItem(item.id, { powerShellInstallCommand: e.target.value })
                  }
                  className="font-mono-code flex-1 min-w-[260px] rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-2 text-xs text-[#89dceb] outline-none focus:border-[#89b4fa]"
                />
              </div>

              {/* Optional Alternative Command */}
              {hasAlt && (
                <div className="mt-2 flex flex-wrap items-center gap-2.5 pl-7">
                  <span className="w-28 shrink-0 text-xs text-[#9399b2]">
                    {t("npm 备选:", "npm Fallback:", "npm 代替:")}
                  </span>
                  <div className="font-mono-code flex-1 min-w-[200px] truncate rounded-lg border border-[#313244] bg-[#11111b]/80 px-3 py-1.5 text-xs text-[#bac2de]">
                    {item.alternativeCommand}
                  </div>
                  <button
                    onClick={() =>
                      onCopyText(item.alternativeCommand, `${item.name} npm`)
                    }
                    className="rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
                  >
                    {t("复制备选", "Copy Alt", "コピー")}
                  </button>
                  <button
                    onClick={() =>
                      onChangeItem(item.id, {
                        powerShellInstallCommand: item.alternativeCommand,
                      })
                    }
                    className="rounded-lg border border-[#45475a] bg-[#313244]/70 px-2.5 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
                  >
                    {t("设为默认", "Use as Default", "既定に設定")}
                  </button>
                </div>
              )}

              {/* Verify Hint */}
              {item.detectCommand && (
                <div className="font-mono-code mt-2.5 pl-7 text-[11px] text-[#7f849c]">
                  {t("验证命令:", "Verify:", "確認:")} {item.detectCommand} {item.versionArgs}{" "}
                  &nbsp;|&nbsp; {t("启动命令:", "Launch:", "起動:")} {item.detectCommand}
                </div>
              )}

              {/* Action Buttons */}
              <div className="mt-3 flex flex-wrap items-center gap-2 pl-7">
                <button
                  disabled={isBusy}
                  onClick={() => onInstallSingle(item)}
                  className="inline-flex items-center gap-1.5 rounded-lg bg-[#89b4fa] px-3.5 py-1.5 text-xs font-semibold text-[#11111b] transition hover:brightness-110 disabled:opacity-50"
                >
                  <Play className="h-3.5 w-3.5 fill-current" />
                  {t("在 PowerShell 中执行", "Run in PowerShell", "PowerShell で実行")}
                </button>
                <button
                  onClick={() =>
                    onCopyText(item.powerShellInstallCommand, item.name)
                  }
                  className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
                >
                  <Copy className="h-3.5 w-3.5" />
                  {t("复制命令", "Copy Command", "コマンドをコピー")}
                </button>
                <button
                  onClick={() => onOpenInTerminal(item)}
                  className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#45475a]"
                >
                  <TerminalSquare className="h-3.5 w-3.5" />
                  {t("终端窗口运行", "Run in Terminal", "外部ターミナルで実行")}
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
