import { FolderOpen, RefreshCw, ArrowRightLeft, History, RotateCcw } from "lucide-react";
import { localizeFolderName, localizeFolderStatus, useI18n } from "../i18n";
import type { FolderSettingsConfig, FolderStatus, KnownFolderStatusItem } from "../types";

interface Props {
  settings: FolderSettingsConfig;
  folders: KnownFolderStatusItem[];
  latestSnapshotSummary: string;
  isBusy: boolean;
  onChangeSettings: (next: FolderSettingsConfig) => void;
  onBrowseFolder: () => void;
  onInspect: () => void;
  onMigrate: () => void;
  onRestoreSnapshot: () => void;
  onRestoreDefaults: () => void;
}

function statusColor(status: FolderStatus) {
  switch (status) {
    case "alreadyAtTarget":
    case "migrated":
      return "text-[#a6e3a1]";
    case "oneDriveSkipped":
      return "text-[#f9e2af]";
    case "failed":
      return "text-[#f38ba8]";
    default:
      return "text-[#89b4fa]";
  }
}

export function FoldersPage({
  settings,
  folders,
  latestSnapshotSummary,
  isBusy,
  onChangeSettings,
  onBrowseFolder,
  onInspect,
  onMigrate,
  onRestoreSnapshot,
  onRestoreDefaults,
}: Props) {
  const { lang, t } = useI18n();

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {t(
            "用户目录重定向 (Windows Known Folders)",
            "Known Folders Redirection",
            "ユーザーフォルダーのリダイレクト (Known Folders)",
          )}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {t(
            "将全部 12 个 Windows 标准用户目录统一映射到指定父目录下（保留 desktop.ini 本地化显示，安全复制不覆盖，自动跳过 OneDrive 托管目录）。",
            "Redirect all 12 standard Windows user folders to a unified parent directory (preserves desktop.ini, safe non-overwriting copy, auto-skips OneDrive folders).",
            "12 個の Windows 標準ユーザーフォルダーを指定した親フォルダー配下へ安全に移行します（desktop.ini 保持・上書きなし安全コピー・OneDrive 自動スキップ）。",
          )}
        </p>
      </div>

      {/* Config Card */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
        <div className="flex flex-wrap items-center gap-2.5">
          <span className="text-sm font-medium text-[#bac2de]">
            {t("目标父目录:", "Target Parent Directory:", "移行先親フォルダー:")}
          </span>
          <input
            type="text"
            value={settings.targetParentDirectory}
            onChange={(e) =>
              onChangeSettings({ ...settings, targetParentDirectory: e.target.value })
            }
            placeholder={t("例如 D:\\__Sys_ShellFolders__", "e.g. D:\\__Sys_ShellFolders__", "例: D:\\__Sys_ShellFolders__")}
            className="font-mono-code flex-1 min-w-[260px] rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-2 text-sm text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
          />
          <button
            onClick={onBrowseFolder}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <FolderOpen className="h-4 w-4" />
            {t("浏览...", "Browse...", "参照...")}
          </button>
          <button
            onClick={onInspect}
            className="inline-flex items-center gap-1.5 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
          >
            <RefreshCw className="h-4 w-4" />
            {t("刷新预览", "Refresh", "更新")}
          </button>
        </div>

        <div className="flex flex-wrap items-center gap-6 text-xs text-[#bac2de]">
          <label className="inline-flex cursor-pointer items-center gap-2">
            <input
              type="checkbox"
              checked={settings.skipOneDriveManaged}
              onChange={(e) =>
                onChangeSettings({ ...settings, skipOneDriveManaged: e.target.checked })
              }
              className="h-4 w-4 accent-[#89b4fa]"
            />
            {t(
              "自动跳过 OneDrive 托管目录（强烈推荐，防止云同步异常）",
              "Skip OneDrive-managed folders (Recommended to avoid cloud sync conflicts)",
              "OneDrive 管理フォルダーを自動スキップ（同期競合防止のため推奨）",
            )}
          </label>
          <label className="inline-flex cursor-pointer items-center gap-2">
            <input
              type="checkbox"
              checked={settings.cleanupOldFilesAfterMigration}
              onChange={(e) =>
                onChangeSettings({
                  ...settings,
                  cleanupOldFilesAfterMigration: e.target.checked,
                })
              }
              className="h-4 w-4 accent-[#89b4fa]"
            />
            {t(
              "迁移并校验后清理原目录旧文件（默认保留原文件以防误删）",
              "Clean up original files after verified migration (kept by default for safety)",
              "移行・検証後に元フォルダーの古いファイルを削除（既定では安全のため保持）",
            )}
          </label>
        </div>
      </div>

      {/* Actions */}
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-2">
          <button
            disabled={isBusy}
            onClick={onMigrate}
            className="inline-flex items-center gap-1.5 rounded-xl bg-[#89b4fa] px-4 py-2 text-sm font-semibold text-[#11111b] transition hover:brightness-110 disabled:opacity-50"
          >
            <ArrowRightLeft className="h-4 w-4" />
            {t("执行安全迁移", "Run Safe Migration", "安全に移行を実行")}
          </button>
          <button
            disabled={isBusy}
            onClick={onRestoreSnapshot}
            className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
          >
            <History className="h-4 w-4" />
            {t("还原到上次快照", "Restore Latest Snapshot", "最新スナップショットに戻す")}
          </button>
          <button
            disabled={isBusy}
            onClick={onRestoreDefaults}
            className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
          >
            <RotateCcw className="h-4 w-4" />
            {t("还原 Windows 默认路径", "Restore Windows Defaults", "Windows 標準パスに戻す")}
          </button>
        </div>
        <span className="text-xs text-[#9399b2]">{latestSnapshotSummary}</span>
      </div>

      {/* Table */}
      <div className="min-h-0 flex-1 overflow-auto rounded-xl border border-[#313244] bg-[#181825]/85">
        <table className="w-full border-collapse text-left text-xs">
          <thead className="sticky top-0 z-10 bg-[#1e1e2e] text-[#a6adc8]">
            <tr className="border-b border-[#313244]">
              <th className="px-3 py-2.5 font-medium">{t("目录", "Folder", "フォルダー")}</th>
              <th className="px-3 py-2.5 font-medium">{t("子目录名", "Subfolder", "サブフォルダー名")}</th>
              <th className="px-3 py-2.5 font-medium">{t("当前系统路径", "Current Path", "現在のシステムパス")}</th>
              <th className="px-3 py-2.5 font-medium">{t("目标映射路径", "Target Path", "移行先パス")}</th>
              <th className="px-3 py-2.5 font-medium">{t("状态", "Status", "状態")}</th>
            </tr>
          </thead>
          <tbody className="divide-y divide-[#313244]/60">
            {folders.map((f) => (
              <tr key={f.key} className="hover:bg-[#313244]/30">
                <td className="whitespace-nowrap px-3 py-2.5 font-medium text-[#cdd6f4]">
                  {localizeFolderName(lang, f.key, f.displayName)}
                </td>
                <td className="font-mono-code whitespace-nowrap px-3 py-2.5 text-[#a6adc8]">
                  {f.subFolderName}
                </td>
                <td className="font-mono-code max-w-[260px] truncate px-3 py-2.5 text-[#bac2de]" title={f.currentPath}>
                  {f.currentPath || "-"}
                </td>
                <td className="font-mono-code max-w-[260px] truncate px-3 py-2.5 text-[#89b4fa]/90" title={f.targetPath}>
                  {f.targetPath || "-"}
                </td>
                <td className={`whitespace-nowrap px-3 py-2.5 font-medium ${statusColor(f.status)}`}>
                  {localizeFolderStatus(lang, f.status, f.statusMessage)}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
