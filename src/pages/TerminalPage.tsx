import { Sparkles, Save, Play } from "lucide-react";
import type { TerminalSettingsConfig, TerminalStepUiItem } from "../types";

interface Props {
  settings: TerminalSettingsConfig;
  resolvedRepoPath: string;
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
  resolvedRepoPath,
  steps,
  isBusy,
  onChangeSettings,
  onToggleStep,
  onRunSelectedSteps,
  onRunSingleStep,
  onSaveConfig,
}: Props) {
  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          终端美化方案 (wocowterm-settings)
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          动态同步 cnb.cool 仓库并逐项编排：机器级 HKLM 字体注册、兼容重定向文档的 $PROFILE、Git Delta 与 Windows Terminal 默认切换 PowerShell 7。
        </p>
      </div>

      {/* Config Card */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
        <div className="grid grid-cols-1 gap-3 md:grid-cols-12">
          <div className="md:col-span-7 flex items-center gap-2.5">
            <span className="w-24 shrink-0 text-xs text-[#a6adc8]">配置仓库 URL:</span>
            <input
              type="text"
              value={settings.repoUrl}
              onChange={(e) => onChangeSettings({ ...settings, repoUrl: e.target.value })}
              className="font-mono-code flex-1 rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
          </div>
          <div className="md:col-span-5 flex items-center gap-2.5">
            <span className="w-20 shrink-0 text-xs text-[#a6adc8]">提示符预设:</span>
            <select
              value={settings.promptPreset}
              onChange={(e) => onChangeSettings({ ...settings, promptPreset: e.target.value })}
              className="flex-1 rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            >
              <option value="rainbow">rainbow (oh-my-posh 彩虹 powerline)</option>
              <option value="starship">starship (双行 Catppuccin)</option>
              <option value="catppuccin">catppuccin (Catppuccin powerline)</option>
            </select>
          </div>

          <div className="md:col-span-7 flex items-center gap-2.5">
            <span className="w-24 shrink-0 text-xs text-[#a6adc8]">本地克隆目录:</span>
            <input
              type="text"
              value={settings.localRepoPath}
              onChange={(e) => onChangeSettings({ ...settings, localRepoPath: e.target.value })}
              placeholder="相对路径默认存放在 .exe 同级目录下（如 wocowterm-settings）"
              className="font-mono-code flex-1 rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-1.5 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
            />
          </div>
          <div className="md:col-span-5 flex items-center">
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
              将 PowerShell 7 设为 WT 默认配置
            </label>
          </div>
        </div>

        <div className="space-y-1 border-t border-[#313244] pt-2.5 text-xs text-[#9399b2]">
          <div>
            <span className="font-medium text-[#bac2de]">实际克隆路径: </span>
            <span className="font-mono-code text-[#89b4fa]">{resolvedRepoPath}</span>
          </div>
          <div>
            安装后仍可在 PowerShell 中通过 <span className="font-mono-code text-[#cba6f7]">Switch-Prompt</span> 随时切换预设。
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
          执行已勾选美化步骤
        </button>
        <button
          onClick={onSaveConfig}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Save className="h-4 w-4" />
          保存终端配置
        </button>
      </div>

      {/* Steps List */}
      <div className="min-h-0 flex-1 overflow-y-auto pr-2 space-y-2.5 pb-2">
        {steps.map((step) => (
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
                <div className="text-sm font-semibold text-[#cdd6f4]">{step.title}</div>
                <div className="mt-0.5 text-xs text-[#9399b2]">{step.description}</div>
              </div>
            </div>

            <div className="flex items-center gap-3">
              <span
                className={`max-w-[240px] truncate text-xs font-medium ${stepStateColor(step.state)}`}
                title={step.statusMessage}
              >
                {step.statusMessage}
              </span>
              <button
                disabled={isBusy}
                onClick={() => onRunSingleStep(step)}
                className="inline-flex items-center gap-1 rounded-lg border border-[#45475a] bg-[#313244]/70 px-3 py-1.5 text-xs text-[#cdd6f4] hover:bg-[#89b4fa] hover:text-[#11111b] disabled:opacity-50"
              >
                <Play className="h-3 w-3 fill-current" />
                单独运行
              </button>
            </div>
          </div>
        ))}
      </div>
    </div>
  );
}
