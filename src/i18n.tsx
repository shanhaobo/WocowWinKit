import { createContext, useContext, type ReactNode } from "react";
import type {
  FolderStatus,
  InstallStatus,
  TerminalStepId,
  UiLang,
} from "./types";

export function resolveInitialUiLang(saved?: string): UiLang {
  if (saved === "zh-CN" || saved === "en" || saved === "ja") {
    return saved;
  }
  const nav = (typeof navigator !== "undefined" ? navigator.language : "").toLowerCase();
  if (nav.startsWith("ja")) return "ja";
  if (nav.startsWith("zh")) return "zh-CN";
  return "en";
}

export function tr(lang: UiLang, zh: string, en: string, ja: string): string {
  if (lang === "en") return en;
  if (lang === "ja") return ja;
  return zh;
}

export interface I18nContextValue {
  lang: UiLang;
  setLang: (next: UiLang) => void;
  t: (zh: string, en: string, ja: string) => string;
}

const I18nContext = createContext<I18nContextValue>({
  lang: "zh-CN",
  setLang: () => {},
  t: (zh) => zh,
});

export function I18nProvider({
  lang,
  setLang,
  children,
}: {
  lang: UiLang;
  setLang: (next: UiLang) => void;
  children: ReactNode;
}) {
  const t = (zh: string, en: string, ja: string) => tr(lang, zh, en, ja);
  return (
    <I18nContext.Provider value={{ lang, setLang, t }}>
      {children}
    </I18nContext.Provider>
  );
}

export function useI18n() {
  return useContext(I18nContext);
}

const FOLDER_NAMES: Record<string, [string, string, string]> = {
  Desktop: ["桌面", "Desktop", "デスクトップ"],
  Documents: ["文档", "Documents", "ドキュメント"],
  Downloads: ["下载", "Downloads", "ダウンロード"],
  Pictures: ["图片", "Pictures", "ピクチャ"],
  Music: ["音乐", "Music", "ミュージック"],
  Videos: ["视频", "Videos", "ビデオ"],
  Favorites: ["收藏夹", "Favorites", "お気に入り"],
  Links: ["链接", "Links", "リンク"],
  SavedGames: ["保存的游戏", "Saved Games", "保存したゲーム"],
  Contacts: ["联系人", "Contacts", "連絡先"],
  Searches: ["搜索", "Searches", "検索"],
  Objects3D: ["3D 对象", "3D Objects", "3D オブジェクト"],
};

export function localizeFolderName(lang: UiLang, key: string, fallback: string): string {
  const entry = FOLDER_NAMES[key];
  return entry ? tr(lang, entry[0], entry[1], entry[2]) : fallback;
}

export function localizeFolderStatus(
  lang: UiLang,
  status: FolderStatus,
  fallback: string,
): string {
  if (lang === "zh-CN") return fallback;
  switch (status) {
    case "alreadyAtTarget":
      return lang === "en" ? "Already at target" : "移行済み（対象パス）";
    case "needsMigration":
      return lang === "en" ? "Pending migration" : "未移行";
    case "oneDriveSkipped":
      return lang === "en" ? "OneDrive managed (skipped)" : "OneDrive 管理（スキップ）";
    case "migrated":
      return lang === "en" ? "Migrated" : "移行完了";
    case "failed":
      return lang === "en" ? `Failed: ${fallback}` : `失敗: ${fallback}`;
  }
}

export function localizeInstallStatus(
  lang: UiLang,
  status: InstallStatus | undefined,
  version: string | undefined,
  fallback?: string,
): string {
  if (!status) {
    return tr(lang, fallback ?? "未检测", "Not checked", "未検出");
  }
  if (lang === "zh-CN" && fallback) return fallback;
  const ver = version && version !== "-" ? ` (${version})` : "";
  switch (status) {
    case "installed":
      return tr(lang, `已安装${ver}`, `Installed${ver}`, `インストール済${ver}`);
    case "upgradeNeeded":
      return tr(
        lang,
        fallback ?? "存在缺失组件/待补装",
        `Missing libs / Upgrade${ver}`,
        `追加コンポーネント未導入${ver}`,
      );
    case "notInstalled":
      return tr(lang, "未安装", "Not installed", "未インストール");
    case "installing":
      return tr(lang, "安装中...", "Installing...", "インストール中...");
    case "failed":
      return tr(
        lang,
        fallback ?? "安装失败",
        `Failed: ${fallback ?? ""}`,
        `失敗: ${fallback ?? ""}`,
      );
    default:
      return tr(lang, fallback ?? "未知", "Unknown", "不明");
  }
}

const TERMINAL_STEP_I18N: Record<
  TerminalStepId,
  { title: [string, string, string]; desc: [string, string, string] }
> = {
  installNerdFontHklm: {
    title: [
      "1. 安装机器级 Nerd Font (HKLM)",
      "1. Install Machine-Wide Nerd Font (HKLM)",
      "1. システム全体へ Nerd Font を登録 (HKLM)",
    ],
    desc: [
      "从 GitHub Release 下载 JetBrainsMono NF 并按需 UAC 提权写入 C:\\Windows\\Fonts 与 HKLM",
      "Download JetBrainsMono NF from GitHub Releases and register in C:\\Windows\\Fonts & HKLM via UAC",
      "GitHub Release から JetBrainsMono NF を取得し、UAC 昇格で C:\\Windows\\Fonts と HKLM に登録します",
    ],
  },
  installPowerShellModules: {
    title: [
      "2. 安装 PowerShell 7 模块",
      "2. Install PowerShell 7 Modules",
      "2. PowerShell 7 モジュールの導入",
    ],
    desc: [
      "通过 pwsh.exe 安装 Terminal-Icons 与 PSFzf 模块",
      "Install Terminal-Icons and PSFzf modules for CurrentUser via pwsh.exe",
      "pwsh.exe 経由で Terminal-Icons と PSFzf モジュールをインストールします",
    ],
  },
  deployConfigFiles: {
    title: [
      "3. 部署内置终端配置文件与主题",
      "3. Deploy Built-in Terminal Profile & Themes",
      "3. 内蔵プロファイルとテーマの展開",
    ],
    desc: [
      "通过 pwsh 动态解析 $PROFILE（兼容重定向后的文档目录），直接写出程序内置的 Profile、starship、oh-my-posh、fastfetch、bat 主题与预设开关",
      "Resolve $PROFILE via pwsh and write embedded Profile, starship, oh-my-posh, fastfetch, bat theme, and prompt preset",
      "pwsh で $PROFILE を解決し、アプリ内蔵のプロファイル・starship・oh-my-posh・fastfetch・bat テーマを直接書き出します",
    ],
  },
  configureGitDelta: {
    title: [
      "4. 配置 Git Delta 分页器",
      "4. Configure Git Delta Pager",
      "4. Git Delta ページャーの設定",
    ],
    desc: [
      "写出程序内置的 gitconfig-delta 至 ~/.config/gitconfig-delta 并关联全局 git include.path",
      "Write embedded gitconfig-delta to ~/.config/gitconfig-delta and link global git include.path",
      "内蔵 gitconfig-delta を ~/.config/gitconfig-delta に出力し、グローバル git include.path に登録します",
    ],
  },
  configureWindowsTerminal: {
    title: [
      "5. 合并 Windows Terminal 设置",
      "5. Merge Windows Terminal Settings",
      "5. Windows Terminal 設定のマージ",
    ],
    desc: [
      "UTF-8 无 BOM 合并内置 Catppuccin Mocha 配色、字体与留白，并将 PowerShell 7 设为默认配置",
      "Merge built-in Catppuccin Mocha color scheme & font (UTF-8 no BOM) and optionally set PowerShell 7 as default",
      "Catppuccin Mocha 配色・フォントを UTF-8 (BOM なし) でマージし、PowerShell 7 を既定プロファイルに設定します",
    ],
  },
};

export function localizeTerminalStep(
  lang: UiLang,
  id: TerminalStepId,
  fallbackTitle: string,
  fallbackDesc: string,
): { title: string; description: string } {
  const item = TERMINAL_STEP_I18N[id];
  if (!item) return { title: fallbackTitle, description: fallbackDesc };
  return {
    title: tr(lang, item.title[0], item.title[1], item.title[2]),
    description: tr(lang, item.desc[0], item.desc[1], item.desc[2]),
  };
}

const SOFTWARE_I18N: Record<
  string,
  { name?: [string, string, string]; cat?: [string, string, string]; desc: [string, string, string] }
> = {
  pwsh7: {
    name: [
      "PowerShell 7 (最新稳定版)",
      "PowerShell 7 (Latest Stable)",
      "PowerShell 7 (最新安定版)",
    ],
    cat: ["核心基础", "Core Base", "コア基盤"],
    desc: [
      "现代跨平台 PowerShell 7，自动安装/更新至 GitHub 最新稳定版 MSI，保留系统 5.1 不动",
      "Cross-platform PowerShell 7 via latest GitHub Release MSI (Winget fallback), keeping Windows PS 5.1 intact",
      "最新の GitHub Release MSI から PowerShell 7 を導入・更新します（システム標準の PS 5.1 は維持）",
    ],
  },
  wt: {
    cat: ["核心基础", "Core Base", "コア基盤"],
    desc: [
      "微软现代多标签终端，支持 Catppuccin 配色与 Nerd Font",
      "Modern multi-tab Windows Terminal with Catppuccin Mocha & Nerd Font support",
      "Catppuccin 配色と Nerd Font に対応した Microsoft 製マルチタブターミナル",
    ],
  },
  zoxide: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "智能目录跳转 (cd / cdi)",
      "Smarter cd command that learns your habits (cd / cdi)",
      "履歴学習型の高速ディレクトリ移動ツール (cd / cdi)",
    ],
  },
  fzf: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "命令行模糊搜索 (Ctrl+R / Ctrl+T / Alt+C)",
      "Command-line fuzzy finder (Ctrl+R / Ctrl+T / Alt+C)",
      "コマンドラインあいまい検索ツール (Ctrl+R / Ctrl+T / Alt+C)",
    ],
  },
  ripgrep: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "极速文本搜索工具",
      "Blazingly fast recursive regex search tool (rg)",
      "超高速な正規表現テキスト検索ツール (rg)",
    ],
  },
  fd: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "现代化 find 替代工具",
      "Fast and user-friendly alternative to find",
      "高速で使いやすいモダンな find 代替ツール",
    ],
  },
  bat: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "带语法高亮和 Catppuccin 主题的 cat 替代工具",
      "Syntax-highlighting cat clone with Catppuccin Mocha theme",
      "シンタックスハイライトと Catppuccin テーマ対応の cat 代替ツール",
    ],
  },
  eza: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "带图标与 Git 状态的现代 ls 替代工具 (ll/la/lt)",
      "Modern ls replacement with file icons and Git status (ll/la/lt)",
      "アイコンと Git 状態表示に対応したモダンな ls 代替ツール (ll/la/lt)",
    ],
  },
  delta: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "高亮分栏 Git Diff 分页器",
      "Side-by-side syntax-highlighting pager for Git diffs",
      "シンタックスハイライト・左右分割対応の Git Diff ページャー",
    ],
  },
  starship: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "双行 Catppuccin 提示符引擎（可选预设）",
      "Two-line Catppuccin prompt engine (optional preset)",
      "2行 Catppuccin プロンプトエンジン（切り替えプリセット）",
    ],
  },
  ohmyposh: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "默认 rainbow / catppuccin 提示符引擎",
      "Prompt theme engine for default rainbow & catppuccin presets",
      "標準 rainbow / catppuccin プリセット用プロンプトエンジン",
    ],
  },
  fastfetch: {
    cat: ["终端美化 CLI", "Terminal CLI", "ターミナル CLI"],
    desc: [
      "Catppuccin Mocha 风格系统信息卡 (ff/neofetch)",
      "Catppuccin Mocha system information fetcher (ff/neofetch)",
      "Catppuccin Mocha スタイルのシステム情報表示ツール (ff/neofetch)",
    ],
  },
  git: {
    cat: ["版本控制", "Version Control", "バージョン管理"],
    desc: [
      "Git 版本控制、Git Delta 分页器配置与日常开发必备",
      "Essential Git version control, Git Bash & Git Delta support",
      "Git バージョン管理・Git Delta 連携および開発必須ツール",
    ],
  },
  gh: {
    cat: ["版本控制", "Version Control", "バージョン管理"],
    desc: [
      "GitHub 官方命令行工具（PR / Issue / Release / Actions / 仓库管理）",
      "Official GitHub CLI for PRs, Issues, Releases, and Actions",
      "GitHub 公式 CLI（PR / Issue / Release / Actions 管理）",
    ],
  },
  nodejs: {
    cat: ["前端 / Tauri v2", "Frontend / Tauri v2", "フロントエンド / Tauri v2"],
    desc: [
      "Tauri v2 前端构建、npm 及 claude-hud 所需运行时",
      "Node.js LTS runtime & npm for Tauri v2 frontend and AI CLIs",
      "Tauri v2 フロントエンドビルド・npm・AI CLI 用 Node.js LTS ランタイム",
    ],
  },
  rustup: {
    name: [
      "Rustup (Rust 工具链)",
      "Rustup (Rust Toolchain)",
      "Rustup (Rust ツールチェーン)",
    ],
    cat: ["Tauri v2 开发", "Tauri v2 Dev", "Tauri v2 開発"],
    desc: [
      "Rust 官方工具链管理器（含 rustc / cargo），Tauri v2 后端编译必备",
      "Official Rust toolchain installer (rustc / cargo) required for Tauri v2",
      "Tauri v2 バックエンドのビルドに必須の公式 Rust ツールチェーン (rustc / cargo)",
    ],
  },
  "msvc-buildtools": {
    cat: ["Tauri v2 开发", "Tauri v2 Dev", "Tauri v2 開発"],
    desc: [
      "自动附加 C++ 桌面开发工作负载 (VCTools + Windows SDK)，Rust/Tauri 链接器必备",
      "Automatically includes VCTools + Windows SDK workload required by Rust/Tauri MSVC linker",
      "C++ デスクトップ開発ワークロード (VCTools + Windows SDK) を自動追加（Rust/Tauri リンカー必須）",
    ],
  },
  webview2: {
    cat: ["Tauri v2 运行时", "Tauri v2 Runtime", "Tauri v2 ランタイム"],
    desc: [
      "Tauri v2 窗口渲染运行时（Win11 默认内置，Win10 缺失时一键补齐）",
      "Edge WebView2 Runtime for Tauri v2 apps (built into Win11, auto-installs if missing on Win10)",
      "Tauri v2 描画ランタイム（Win11 標準搭載、未導入環境で自動補完）",
    ],
  },
  dotnet10: {
    cat: ["开发 SDK", "Dev SDK", "開発 SDK"],
    desc: [
      "Microsoft .NET 10 开发工具包（C# / WPF / 控制台项目编译与测试）",
      "Microsoft .NET 10 SDK for building and testing C# / WPF / console apps",
      "C# / WPF / コンソール開発用 Microsoft .NET 10 SDK",
    ],
  },
  python: {
    name: [
      "Python 3.13 + 常用科学计算与图像库",
      "Python 3.13 + Scientific & Imaging Bundle",
      "Python 3.13 + 科学技術計算・画像処理ライブラリ一式",
    ],
    cat: ["Python 开发", "Python Dev", "Python 開発"],
    desc: [
      "Python 3.13 运行时（自动加入 PATH）并自动通过 pip 预装 numpy、pillow、pandas、scipy、matplotlib、requests、tqdm、pyyaml、openpyxl",
      "Python 3.13 (added to PATH) with auto-installed pip packages: numpy, pillow, pandas, scipy, matplotlib, requests, tqdm, pyyaml, openpyxl",
      "Python 3.13（PATH 自動追加）＋ pip で numpy, pillow, pandas, scipy, matplotlib, requests, tqdm, pyyaml, openpyxl を一括導入",
    ],
  },
};

export function localizeSoftwareItem(
  lang: UiLang,
  id: string,
  name: string,
  category: string,
  description: string,
) {
  const entry = SOFTWARE_I18N[id];
  if (!entry || lang === "zh-CN") {
    return { name, category, description };
  }
  return {
    name: entry.name ? tr(lang, entry.name[0], entry.name[1], entry.name[2]) : name,
    category: entry.cat ? tr(lang, entry.cat[0], entry.cat[1], entry.cat[2]) : category,
    description: tr(lang, entry.desc[0], entry.desc[1], entry.desc[2]),
  };
}

const AICLI_DESC_I18N: Record<string, [string, string, string]> = {
  antigravity: [
    "Google Antigravity 官方终端 AI 编程助手，安装至 %LOCALAPPDATA%\\agy\\bin 并自动加入 PATH。",
    "Google Antigravity official terminal AI coding agent, installed to %LOCALAPPDATA%\\agy\\bin and added to PATH.",
    "Google Antigravity 公式ターミナル AI コーディングエージェント（%LOCALAPPDATA%\\agy\\bin に導入し PATH へ追加）。",
  ],
  codex: [
    "OpenAI 官方终端编码代理，支持原生 PowerShell 脚本安装，也可通过 Node.js npm 全局安装。",
    "OpenAI official terminal coding agent via native PowerShell installer or global npm package.",
    "OpenAI 公式ターミナルコーディングエージェント（PowerShell スクリプトまたは npm グローバル導入に対応）。",
  ],
  "claude-code": [
    "Anthropic 官方终端 AI 编程助手，推荐先安装 Git for Windows，原生脚本无需管理员权限。",
    "Anthropic official terminal AI coding assistant (Git for Windows recommended; no admin required).",
    "Anthropic 公式ターミナル AI アシスタント（Git for Windows 推奨・管理者権限不要）。",
  ],
};

export function localizeAiCliDesc(lang: UiLang, id: string, fallback: string): string {
  const entry = AICLI_DESC_I18N[id];
  if (!entry || lang === "zh-CN") return fallback;
  return tr(lang, entry[0], entry[1], entry[2]);
}
