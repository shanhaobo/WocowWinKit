import {
  AlertTriangle,
  CheckCircle2,
  Play,
  RefreshCw,
  Shield,
  Terminal,
  FolderKanban,
  Globe,
  Sparkles,
  XCircle,
} from "lucide-react";
import type { AppConfig, EnvironmentHealthReport } from "../types";

interface Props {
  config: AppConfig;
  health: EnvironmentHealthReport | null;
  isBusy: boolean;
  onRefreshHealth: () => void;
  onRunOneClick: () => void;
}

function BoolBadge({ ok, trueText = "已就绪", falseText = "未安装" }: { ok: boolean; trueText?: string; falseText?: string }) {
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
  isBusy,
  onRefreshHealth,
  onRunOneClick,
}: Props) {
  return (
    <div className="h-full overflow-y-auto pr-2 space-y-5">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          概览与一键装机
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          按严格依赖顺序自动完成：用户目录重定向 → PowerShell 7 最新版 / WT / Git → 终端 CLI 工具 → 内置终端美化方案 → 开发工具与自定义软件
        </p>
      </div>

      {health?.gitHubDnsHijacked && (
        <div className="flex items-start gap-3 rounded-xl border border-[#f9e2af]/40 bg-[#f9e2af]/10 p-4 text-sm text-[#f9e2af]">
          <AlertTriangle className="mt-0.5 h-5 w-5 shrink-0" />
          <div>
            <div className="font-semibold">检测到 GitHub DNS 回环劫持告警</div>
            <div className="mt-0.5 text-[#f9e2af]/85">{health.gitHubDnsDetail}</div>
          </div>
        </div>
      )}

      {/* Hero Action Card */}
      <div className="relative overflow-hidden rounded-2xl border border-[#89b4fa]/25 bg-gradient-to-br from-[#1e1e2e] via-[#1e1e2e] to-[#26263d] p-5 shadow-lg">
        <div className="flex flex-wrap items-center justify-between gap-4">
          <div className="space-y-1.5">
            <div className="inline-flex items-center gap-2 text-lg font-semibold text-[#cdd6f4]">
              <Sparkles className="h-5 w-5 text-[#cba6f7]" />
              一键全自动配置新机
            </div>
            <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-[#a6adc8]">
              <span>
                目标父目录:{" "}
                <strong className="font-mono-code text-[#89b4fa]">
                  {config.folders.targetParentDirectory}
                </strong>
              </span>
              <span>|</span>
              <span>PowerShell 7: 最新稳定版</span>
              <span>|</span>
              <span>
                提示符预设:{" "}
                <strong className="text-[#cba6f7]">{config.terminal.promptPreset}</strong>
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
              重新体检
            </button>
            <button
              disabled={isBusy}
              onClick={onRunOneClick}
              className="inline-flex items-center gap-2 rounded-xl bg-gradient-to-r from-[#89b4fa] to-[#cba6f7] px-5 py-2.5 text-sm font-semibold text-[#11111b] shadow-md transition hover:brightness-110 disabled:opacity-50"
            >
              <Play className="h-4 w-4 fill-current" />
              一键按序执行全部
            </button>
          </div>
        </div>
      </div>

      {/* Environment Health Grid */}
      <div>
        <div className="mb-3 flex items-center justify-between">
          <h2 className="text-base font-semibold text-[#cdd6f4]">本机环境体检状态</h2>
          {health && (
            <span className="text-xs text-[#6c7086]">上次体检: {health.checkedAt}</span>
          )}
        </div>

        <div className="grid grid-cols-1 gap-3 md:grid-cols-2 xl:grid-cols-3">
          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Shield className="h-3.5 w-3.5 text-[#89b4fa]" />
              权限与包管理器
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">运行模式</span>
                <span className="truncate font-medium text-[#cdd6f4]">
                  {health?.isAdministrator ? "管理员" : "普通权限 (推荐)"}
                </span>
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">winget 可用</span>
                <BoolBadge ok={!!health?.wingetAvailable} trueText="可用" falseText="不可用" />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Terminal className="h-3.5 w-3.5 text-[#74c7ec]" />
              PowerShell 环境
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">PowerShell 7</span>
                <BoolBadge
                  ok={!!health?.powerShell7Installed}
                  trueText={health?.powerShell7Version ?? "已安装"}
                  falseText="未安装"
                />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">PS 5.1 保留</span>
                <BoolBadge ok={!!health?.powerShell51InPath} trueText="正常" falseText="缺失" />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <FolderKanban className="h-3.5 w-3.5 text-[#f9e2af]" />
              用户目录重定向
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">已到位目录</span>
                <span className="font-semibold text-[#cdd6f4]">
                  {health ? `${health.foldersAtTarget} / ${health.foldersTotal}` : "-"}
                </span>
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">OneDrive 托管</span>
                <span className="text-[#a6adc8]">{health?.foldersOneDriveCount ?? 0} 个</span>
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Terminal className="h-3.5 w-3.5 text-[#a6e3a1]" />
              终端基础组件
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">Windows Terminal</span>
                <BoolBadge ok={!!health?.windowsTerminalInstalled} />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">Git for Windows</span>
                <BoolBadge ok={!!health?.gitInstalled} />
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Sparkles className="h-3.5 w-3.5 text-[#cba6f7]" />
              内置终端美化状态
            </div>
            <div className="mt-2.5 space-y-1.5 text-sm">
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">字体 (HKLM)</span>
                <BoolBadge ok={!!health?.nerdFontInstalledHklm} trueText="已注册" falseText="未注册" />
              </div>
              <div className="flex items-center justify-between gap-2">
                <span className="text-[#a6adc8]">内置配置 / 预设</span>
                {health?.terminalConfigsDeployed ? (
                  <BoolBadge
                    ok={true}
                    trueText={`已部署 (${health.currentPromptPreset})`}
                  />
                ) : (
                  <span className="font-medium text-[#cba6f7]">
                    {health?.currentPromptPreset ?? "未设置"}
                  </span>
                )}
              </div>
            </div>
          </div>

          <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4">
            <div className="flex items-center gap-2 text-xs font-medium text-[#9399b2]">
              <Globe className="h-3.5 w-3.5 text-[#89dceb]" />
              GitHub 网络解析
            </div>
            <div className="mt-2.5 text-xs leading-relaxed text-[#bac2de]">
              {health?.gitHubDnsDetail ?? "等待体检..."}
            </div>
          </div>
        </div>
      </div>

      {/* Pipeline Reference */}
      <div className="rounded-xl border border-[#313244] bg-[#181825]/80 p-4">
        <div className="text-sm font-semibold text-[#cdd6f4]">一键全流程依赖顺序说明</div>
        <ol className="mt-2.5 space-y-1.5 text-xs leading-relaxed text-[#a6adc8]">
          <li>1. 用户目录重定向（先于 Profile 部署，确保 pwsh 的 $PROFILE 自动指向新文档目录）</li>
          <li>2. 核心基础依赖：PowerShell 7 最新稳定版（GitHub Releases MSI 优先，winget 备选）、Windows Terminal、Git</li>
          <li>3. 终端美化 CLI 工具与运行时（zoxide / fzf / rg / fd / bat / eza / delta / starship / oh-my-posh / fastfetch / Node.js）</li>
          <li>4. 内置终端美化编排（免外部仓库克隆）：机器级 HKLM 字体 → PS7 模块 → 写出内置 Profile 与主题 → Git Delta → WT 配色与默认切 PS7</li>
          <li>5. 安装软件清单中其余开发工具（如 GitHub CLI）与用户自行追加的自定义软件</li>
        </ol>
      </div>
    </div>
  );
}
