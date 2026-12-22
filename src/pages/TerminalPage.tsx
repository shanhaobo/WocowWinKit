import { Sparkles, Save, Play } from "lucide-react";
import { localizeTerminalStep, useI18n } from "../i18n";
import type { TerminalSettingsConfig, TerminalStepUiItem } from "../types";

interface Props {
  settings: TerminalSettingsConfig;
  steps: TerminalStepUiItem[];
  isBusy: boolean;
  onChangeSettings: (next: TerminalSettingsConfig) => void;
  onToggleStep: (id: TerminalStepUiItem["id"], selected: boolean) => void;
  onRunSelectedSteps: () => void;
  onRunSingleStep: (step: TerminalStepUiItem) => void;
  onSaveConfig: () => void;
}

function stepStateColor(state: TerminalStepUiItem["state"]) {
  switch (state) {
    case "completed":
      return "text-[#a6e3a1]";
    case "running":
      return "text-[#89b4fa]";
    case "failed":
      return "text-[#f38ba8]";
    default:
      return "text-[#9399b2]";
  }
}

export function TerminalPage({
  settings,
  steps,
  isBusy,
  onChangeSettings,
  onToggleStep,
  onRunSelectedSteps,
  onRunSingleStep,
  onSaveConfig,
}: Props) {
  const { lang, t } = useI18n();

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {t(
            "终端美化方案 (内置开箱即用)",
            "Terminal Beautification (Built-in Assets)",
            "ターミナル美化プラン（全設定アプリ内蔵）",
          )}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {t(
            "全部主题、Profile 与终端配置已直接内置于程序中（无需 Git Clone 外部仓库）：机器级 HKLM 字体注册、兼容重定向文档的 $PROFILE、Git Delta 与 Windows Terminal 默认切换 PowerShell 7。",
            "All themes, PowerShell 7 $PROFILE, and Windows Terminal schemes are embedded directly in the executable (zero git clone): HKLM Nerd Font, modules, Git Delta, and WT defaults.",
            "すべてのテーマ・プロファイル・配色は実行ファイルに内蔵済み（外部 Git クローン不要）：HKLM フォント登録、$PROFILE 展開、Git Delta、WT 既定 PS7 化。",
          )}
        </p>
      </div>

      {/* Config Card */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
        <div className="grid grid-cols-1 gap-3 md:grid-cols-12">
          <div className="md:col-span-6 flex items-center gap-2.5">
            <span className="w-24 shrink-0 text-xs text-[#a6adc8]">
              {t("提示符预设:", "Prompt Preset:", "プロンプト:")}
            </span>
            <select
              value={settings.promptPreset}
              onChange={(e) => onChangeSettings({ ...settings, promptPreset: e.target.value })}
              className="flex-1 rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            >
              <option value="rainbow">rainbow (oh-my-posh Powerline)</option>
              <option value="starship">starship (Catppuccin 2-line)</option>
              <option value="catppuccin">catppuccin (Catppuccin Powerline)</option>
            </select>
          </div>

          <div className="md:col-span-6 flex items-center">
            <label className="inline-flex cursor-pointer items-center gap-2 text-xs text-[#bac2de]">
              <input
                type="checkbox"
                checked={settings.setPowerShell7AsWtDefault}
                onChange={(e) =>
                  onChangeSettings({
                    ...settings,
                    setPowerShell7AsWtDefault: e.target.checked,
                  })
                }
                className="h-4 w-4 accent-[#89b4fa]"
              />
              {t(
                "将 PowerShell 7 设为 WT 默认配置",
                "Set PowerShell 7 as Windows Terminal default profile",
                "PowerShell 7 を Windows Terminal の既定プロファイルに設定",
              )}
            </label>
          </div>
        </div>

        <div className="space-y-1 border-t border-[#313244] pt-2.5 text-xs text-[#9399b2]">
          <div>
            <span className="font-medium text-[#bac2de]">
              {t("已内置配置资源: ", "Embedded Assets: ", "内蔵アセット: ")}
            </span>
            <span className="font-mono-code text-[#89b4fa]">
              Microsoft.PowerShell_profile.ps1 · starship.toml · powerlevel10k_rainbow.omp.json · catppuccin_mocha.omp.json · fastfetch.jsonc · Catppuccin Mocha.tmTheme · gitconfig-delta · windows-terminal-defaults.jsonc
            </span>
          </div>
          <div>
            {t(
              "安装后仍可在 PowerShell 中通过 Switch-Prompt 随时切换预设。",
              "After setup, run Switch-Prompt in PowerShell anytime to switch prompt presets.",
              "導入後も PowerShell 上で Switch-Prompt コマンドによりいつでもプリセットを切り替え可能です。",
            )}
          </div>
        </div>
      </div>

      {/* Action Bar */}
      <div className="flex flex-wrap items-center gap-2">
        <button
          disabled={isBusy}
          onClick={onRunSelectedSteps}
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#89b4fa] px-4 py-2 text-sm font-semibold text-[#11111b] transition hover:brightness-110 disabled:opacity-50"
        >
          <Sparkles className="h-4 w-4" />
          {t("执行已勾选美化步骤", "Run Selected Steps", "選択した美化ステップを実行")}
        </button>
        <button
          onClick={onSaveConfig}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Save className="h-4 w-4" />
          {t("保存终端配置", "Save", "設定を保存")}
        </button>
      </div>

      {/* Steps List */}
      <div className="min-h-0 flex-1 overflow-y-auto pr-2 space-y-2.5 pb-2">
        {steps.map((step) => {
          const loc = localizeTerminalStep(lang, step.id, step.title, step.description);
          const statusMsg =
            step.state === "pending"
              ? t("待执行", "Pending", "待機中")
              : step.state === "running"
                ? t("执行中...", "Running...", "実行中...")
                : step.statusMessage;
          return (
            <div
              key={step.id}
              className="flex flex-wrap items-center justify-between gap-3 rounded-xl border border-[#313244] bg-[#181825]/90 px-4 py-3 hover:border-[#45475a]"
            >
              <div className="flex items-start gap-3 flex-1 min-w-[260px]">
                <input
                  type="checkbox"
                  checked={step.isSelected}
                  onChange={(e) => onToggleStep(step.id, e.target.checked)}
                  className="mt-1 h-4 w-4 accent-[#89b4fa]"
                />
                <div>
                  <div className="text-sm font-semibold text-[#cdd6f4]">{loc.title}</div>
                  <div className="mt-0.5 text-xs text-[#9399b2]">{loc.description}</div>
                </div>
              </div>

              <div className="flex items-center gap-3">
                <span
                  className={`max-w-[240px] truncate text-xs font-medium ${stepStateColor(step.state)}`}
                  title={statusMsg}
                >
                  {statusMsg}
                </span>
                <button
                  disabled={isBusy}
                  onClick={() => onRunSingleStep(step)}
                  className="inline-flex items-center gap-1 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#89b4fa] hover:text-[#11111b] disabled:opacity-50"
                >
                  <Play className="h-3 w-3 fill-current" />
                  {t("单独运行", "Run", "単体実行")}
                </button>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
