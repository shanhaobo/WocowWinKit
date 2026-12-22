import {
  AlertTriangle,
  CheckCircle2,
  Globe,
  Keyboard,
  Languages,
  Play,
  RefreshCw,
  RotateCcw,
  Save,
  XCircle,
} from "lucide-react";
import { useI18n } from "../i18n";
import type { LanguageEnvironmentStatus, LanguageSettingsConfig } from "../types";

interface Props {
  settings: LanguageSettingsConfig;
  status: LanguageEnvironmentStatus | null;
  isBusy: boolean;
  onChangeSettings: (next: LanguageSettingsConfig) => void;
  onRefreshStatus: () => void;
  onApply: () => void;
  onSaveConfig: () => void;
  onPresetAddChineseKeepEnglishUi: () => void;
  onPresetTrilingual: () => void;
}

function StatusPill({
  ok,
  okText,
  pendingText,
}: {
  ok: boolean;
  okText: string;
  pendingText: string;
}) {
  return ok ? (
    <span className="inline-flex items-center gap-1 rounded-full bg-[#a6e3a1]/15 px-2.5 py-0.5 text-xs font-medium text-[#a6e3a1]">
      <CheckCircle2 className="h-3.5 w-3.5" />
      {okText}
    </span>
  ) : (
    <span className="inline-flex items-center gap-1 rounded-full bg-[#45475a]/55 px-2.5 py-0.5 text-xs font-medium text-[#bac2de]">
      <XCircle className="h-3.5 w-3.5 text-[#f9e2af]" />
      {pendingText}
    </span>
  );
}

export function LanguagePage({
  settings,
  status,
  isBusy,
  onChangeSettings,
  onRefreshStatus,
  onApply,
  onSaveConfig,
  onPresetAddChineseKeepEnglishUi,
  onPresetTrilingual,
}: Props) {
  const { t } = useI18n();

  const anySelected =
    settings.installZhCnPack ||
    settings.installEnUsPack ||
    settings.installJaJpPack ||
    settings.addZhCnIme ||
    settings.addEnUsKeyboard ||
    settings.addJaJpIme ||
    Boolean(settings.targetSystemLocale.trim()) ||
    Boolean(settings.targetDisplayLanguage.trim()) ||
    Boolean(settings.targetRegionPreset.trim());

  const packCards: {
    key: "installZhCnPack" | "installEnUsPack" | "installJaJpPack";
    code: string;
    title: string;
    desc: string;
    installed: boolean;
  }[] = [
    {
      key: "installZhCnPack",
      code: "zh-CN",
      title: t("简体中文语言包", "Simplified Chinese Pack", "中国語（簡体字）言語パック"),
      desc: t(
        "微软官方 zh-CN 语言包、中文字体与基础输入词库",
        "Official zh-CN language pack, Chinese fonts & typing lexicon",
        "公式 zh-CN 言語パック・中国語フォント・入力辞書",
      ),
      installed: !!status?.zhCnPackInstalled,
    },
    {
      key: "installEnUsPack",
      code: "en-US",
      title: t("英语（美国）语言包", "English (US) Pack", "英語（米国）言語パック"),
      desc: t(
        "微软官方 en-US 语言包、英文界面与拼写词库",
        "Official en-US language pack, UI strings & proofing tools",
        "公式 en-US 言語パック・英語 UI と校正辞書",
      ),
      installed: !!status?.enUsPackInstalled,
    },
    {
      key: "installJaJpPack",
      code: "ja-JP",
      title: t("日语语言包", "Japanese Pack", "日本語 言語パック"),
      desc: t(
        "微软官方 ja-JP 语言包、日语字体 (Yu Gothic/Meiryo) 与假名汉字词库",
        "Official ja-JP language pack, Japanese fonts & Kana/Kanji lexicon",
        "公式 ja-JP 言語パック・日本語フォント・かな漢字変換辞書",
      ),
      installed: !!status?.jaJpPackInstalled,
    },
  ];

  const imeCards: {
    key: "addEnUsKeyboard" | "addZhCnIme" | "addJaJpIme";
    code: string;
    title: string;
    desc: string;
    installed: boolean;
  }[] = [
    {
      key: "addEnUsKeyboard",
      code: "en-US",
      title: t("英语键盘 (US Keyboard)", "English (US Keyboard)", "英語キーボード (US)"),
      desc: t(
        "标准美式英文输入，适合终端与代码编写",
        "Standard US English keyboard layout for coding & terminals",
        "コーディングやターミナル操作に最適な標準 US 配列",
      ),
      installed: !!status?.englishKeyboardInstalled,
    },
    {
      key: "addZhCnIme",
      code: "zh-CN",
      title: t("简体中文（微软拼音）", "Chinese (Microsoft Pinyin)", "中国語（Microsoft ピンイン）"),
      desc: t(
        "Windows 原生微软拼音输入法（无需重启立即生效）",
        "Built-in Windows Microsoft Pinyin IME (takes effect immediately)",
        "Windows 標準の Microsoft ピンイン入力（再起動不要で即時有効）",
      ),
      installed: !!status?.chineseImeInstalled,
    },
    {
      key: "addJaJpIme",
      code: "ja-JP",
      title: t("日语（Microsoft IME）", "Japanese (Microsoft IME)", "日本語（Microsoft IME）"),
      desc: t(
        "Windows 原生日语罗马字/假名输入法（无需重启立即生效）",
        "Built-in Windows Microsoft Japanese IME (Romaji / Kana input)",
        "Windows 標準の日本語 Microsoft IME（ローマ字・かな入力対応）",
      ),
      installed: !!status?.japaneseImeInstalled,
    },
  ];

  return (
    <div className="flex h-full flex-col gap-3.5 overflow-hidden">
      <div>
        <h1 className="text-2xl font-semibold tracking-tight text-[#cdd6f4]">
          {t(
            "系统语言与区域（中文 / 英语 / 日语）",
            "System Language & Region (Chinese / English / Japanese)",
            "システム言語と地域（中国語 / 英語 / 日本語）",
          )}
        </h1>
        <p className="mt-1 text-sm text-[#a6adc8]">
          {t(
            "支持为 Windows 一键安装简体中文 (zh-CN)、英语 (en-US) 与日语 (ja-JP) 语言包、输入法与防乱码区域设置（既可单独执行，也可在首页一键装机中联动，绝不自动强制重启）。",
            "Install Simplified Chinese (zh-CN), English (en-US), and Japanese (ja-JP) language packs, IMEs, and non-Unicode system locales on demand without forced reboots.",
            "Windows に中国語 (zh-CN)・英語 (en-US)・日本語 (ja-JP) の言語パック、IME、非 Unicode 地域設定を一括追加します（強制再起動なし）。",
          )}
        </p>
      </div>

      {status?.isSingleLanguageEdition && (
        <div className="flex items-start gap-3 rounded-xl border border-[#f9e2af]/40 bg-[#f9e2af]/10 p-3.5 text-xs text-[#f9e2af]">
          <AlertTriangle className="mt-0.5 h-4 w-4 shrink-0" />
          <div>
            <span className="font-semibold">
              {t(
                `检测到 Windows 单语言版 (${status.editionId})：`,
                `Windows Single Language Edition detected (${status.editionId}): `,
                `Windows 単一言語エディションを検出 (${status.editionId})：`,
              )}
            </span>
            {t(
              "系统版本限制切换 Windows 界面显示语言，但多国字体、中/英/日输入法与非 Unicode 防乱码区域均可正常安装生效。",
              "Display language switching is restricted by this Windows SKU, but language fonts, Chinese/Japanese IMEs, and non-Unicode locale changes still work normally.",
              "OS エディションの制限により表示言語の切り替えはできませんが、フォント・IME・非 Unicode ロケール設定は正常に適用可能です。",
            )}
          </div>
        </div>
      )}

      {/* Live OS Language Status Summary */}
      <div className="grid grid-cols-1 gap-2.5 sm:grid-cols-2 xl:grid-cols-4">
        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 px-3.5 py-2.5">
          <div className="text-[11px] text-[#9399b2]">
            {t("已装系统语言包", "Installed Language Packs", "導入済み言語パック")}
          </div>
          <div className="mt-1 truncate font-mono-code text-xs font-semibold text-[#cdd6f4]">
            {status
              ? status.installedLanguagePacks.length > 0
                ? status.installedLanguagePacks.join(", ")
                : "-"
              : "..."}
          </div>
        </div>

        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 px-3.5 py-2.5">
          <div className="text-[11px] text-[#9399b2]">
            {t("当前输入法顺序", "Active Input Order", "現在の入力方式リスト")}
          </div>
          <div className="mt-1 truncate font-mono-code text-xs font-semibold text-[#89b4fa]">
            {status && status.userLanguages.length > 0
              ? status.userLanguages.join(" → ")
              : "..."}
          </div>
        </div>

        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 px-3.5 py-2.5">
          <div className="text-[11px] text-[#9399b2]">
            {t("非 Unicode 程序区域", "Non-Unicode System Locale", "非 Unicode システムロケール")}
          </div>
          <div className="mt-1 text-xs font-semibold text-[#cdd6f4]">
            {status?.systemLocaleName ?? "..."}
          </div>
        </div>

        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 px-3.5 py-2.5">
          <div className="text-[11px] text-[#9399b2]">
            {t("系统界面 / 时区", "Windows Display UI / TimeZone", "表示言語 / タイムゾーン")}
          </div>
          <div className="mt-1 truncate text-xs font-semibold text-[#cba6f7]">
            {status
              ? `${status.currentDisplayLanguage} · ${status.timeZoneId}`
              : "..."}
          </div>
        </div>
      </div>

      {/* Action Bar */}
      <div className="flex flex-wrap items-center gap-2">
        <button
          disabled={isBusy || !anySelected}
          onClick={onApply}
          className="inline-flex items-center gap-1.5 rounded-xl bg-[#89b4fa] px-4 py-2 text-sm font-semibold text-[#11111b] transition hover:brightness-110 disabled:opacity-50"
        >
          <Play className="h-4 w-4 fill-current" />
          {t("执行已选语言配置", "Apply Selected Language Settings", "選択した言語設定を適用")}
        </button>
        <button
          disabled={isBusy}
          onClick={onRefreshStatus}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RefreshCw className={`h-4 w-4 ${isBusy ? "animate-spin" : ""}`} />
          {t("重新检测", "Refresh", "再検出")}
        </button>
        <button
          disabled={isBusy}
          onClick={onPresetAddChineseKeepEnglishUi}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3 py-2 text-xs text-[#cdd6f4] hover:bg-[#45475a] disabled:opacity-50"
        >
          <RotateCcw className="h-3.5 w-3.5" />
          {t(
            "预设：补齐中文（保原界面）",
            "Preset: Add Chinese (Keep UI)",
            "プリセット：中国語追加（UI 維持）",
          )}
        </button>
        <button
          disabled={isBusy}
          onClick={onPresetTrilingual}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#cba6f7]/35 bg-[#cba6f7]/10 px-3 py-2 text-xs font-medium text-[#cba6f7] hover:bg-[#cba6f7]/20 disabled:opacity-50"
        >
          <Languages className="h-3.5 w-3.5" />
          {t(
            "预设：中 + 英 + 日三语输入",
            "Preset: CN + EN + JP Trilingual",
            "プリセット：中・英・日 3言語一括",
          )}
        </button>
        <button
          onClick={onSaveConfig}
          className="inline-flex items-center gap-1.5 rounded-xl border border-[#45475a] bg-[#313244]/70 px-3.5 py-2 text-sm text-[#cdd6f4] hover:bg-[#45475a]"
        >
          <Save className="h-4 w-4" />
          {t("保存配置", "Save", "保存")}
        </button>
      </div>

      {/* Scrollable Sections */}
      <div className="min-h-0 flex-1 overflow-y-auto pr-2 space-y-3 pb-2">
        {/* Section 1: Windows Language Packs */}
        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="inline-flex items-center gap-2 text-sm font-semibold text-[#cdd6f4]">
              <Globe className="h-4 w-4 text-[#89b4fa]" />
              {t(
                "1. 下载并安装 Windows 系统语言包（按需 UAC 提权，已安装自动跳过）",
                "1. Install Windows Language Packs (On-demand UAC via Windows Update; skips if installed)",
                "1. Windows システム言語パックの導入（UAC 昇格・導入済みは自動スキップ）",
              )}
            </div>
            <span className="text-[11px] text-[#7f849c]">
              {t("走 Windows Update 在线拉取", "Via Windows Update", "Windows Update 経由")}
            </span>
          </div>

          <div className="grid grid-cols-1 gap-2.5 md:grid-cols-3">
            {packCards.map((c) => {
              const checked = settings[c.key];
              return (
                <label
                  key={c.key}
                  className={`flex cursor-pointer flex-col justify-between gap-2.5 rounded-xl border p-3.5 transition ${
                    checked
                      ? "border-[#89b4fa]/50 bg-[#11111b]/80"
                      : "border-[#313244] bg-[#11111b]/40 hover:border-[#45475a]"
                  }`}
                >
                  <div className="flex items-start gap-2.5">
                    <input
                      type="checkbox"
                      checked={checked}
                      onChange={(e) =>
                        onChangeSettings({ ...settings, [c.key]: e.target.checked })
                      }
                      className="mt-0.5 h-4 w-4 accent-[#89b4fa]"
                    />
                    <div className="min-w-0">
                      <div className="flex items-center gap-1.5">
                        <span className="text-xs font-semibold text-[#cdd6f4]">{c.title}</span>
                        <span className="font-mono-code rounded bg-[#313244] px-1.5 py-0.5 text-[10px] text-[#89b4fa]">
                          {c.code}
                        </span>
                      </div>
                      <div className="mt-1 text-[11px] leading-relaxed text-[#9399b2]">
                        {c.desc}
                      </div>
                    </div>
                  </div>
                  <div className="pl-6">
                    <StatusPill
                      ok={c.installed}
                      okText={t("已安装", "Installed", "導入済")}
                      pendingText={t("未安装", "Not installed", "未導入")}
                    />
                  </div>
                </label>
              );
            })}
          </div>
        </div>

        {/* Section 2: Keyboards & IMEs */}
        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
          <div className="flex flex-wrap items-center justify-between gap-3">
            <div className="inline-flex items-center gap-2 text-sm font-semibold text-[#cdd6f4]">
              <Keyboard className="h-4 w-4 text-[#a6e3a1]" />
              {t(
                "2. 添加键盘与多语言输入法（无需重启立即生效，保留已有其他语言）",
                "2. Keyboards & Input Methods (Takes effect immediately; preserves existing layouts)",
                "2. キーボードと多言語 IME の追加（再起動不要で即時反映）",
              )}
            </div>
            <label className="inline-flex cursor-pointer items-center gap-2 text-xs text-[#bac2de]">
              <input
                type="checkbox"
                checked={settings.keepEnglishInputFirst}
                onChange={(e) =>
                  onChangeSettings({
                    ...settings,
                    keepEnglishInputFirst: e.target.checked,
                  })
                }
                className="h-4 w-4 accent-[#89b4fa]"
              />
              {t(
                "保持英语 (en-US) 排第一位（终端防误触，Win+Space 切中/日）",
                "Keep English (en-US) first (prevents IME popup in terminals; Win+Space to switch)",
                "英語 (en-US) を先頭に維持（ターミナル誤入力防止・Win+Space で切替）",
              )}
            </label>
          </div>

          <div className="grid grid-cols-1 gap-2.5 md:grid-cols-3">
            {imeCards.map((c) => {
              const checked = settings[c.key];
              return (
                <label
                  key={c.key}
                  className={`flex cursor-pointer flex-col justify-between gap-2.5 rounded-xl border p-3.5 transition ${
                    checked
                      ? "border-[#a6e3a1]/45 bg-[#11111b]/80"
                      : "border-[#313244] bg-[#11111b]/40 hover:border-[#45475a]"
                  }`}
                >
                  <div className="flex items-start gap-2.5">
                    <input
                      type="checkbox"
                      checked={checked}
                      onChange={(e) =>
                        onChangeSettings({ ...settings, [c.key]: e.target.checked })
                      }
                      className="mt-0.5 h-4 w-4 accent-[#89b4fa]"
                    />
                    <div className="min-w-0">
                      <div className="flex items-center gap-1.5">
                        <span className="text-xs font-semibold text-[#cdd6f4]">{c.title}</span>
                        <span className="font-mono-code rounded bg-[#313244] px-1.5 py-0.5 text-[10px] text-[#a6e3a1]">
                          {c.code}
                        </span>
                      </div>
                      <div className="mt-1 text-[11px] leading-relaxed text-[#9399b2]">
                        {c.desc}
                      </div>
                    </div>
                  </div>
                  <div className="pl-6">
                    <StatusPill
                      ok={c.installed}
                      okText={t("已启用", "Added", "追加済")}
                      pendingText={t("未添加", "Not added", "未追加")}
                    />
                  </div>
                </label>
              );
            })}
          </div>
        </div>

        {/* Section 3: Non-Unicode Locale, Display UI Language & Region/TimeZone */}
        <div className="rounded-xl border border-[#313244] bg-[#181825]/90 p-4 space-y-3">
          <div className="inline-flex items-center gap-2 text-sm font-semibold text-[#cdd6f4]">
            <Languages className="h-4 w-4 text-[#cba6f7]" />
            {t(
              "3. 防乱码区域、Windows 界面显示语言与时区（按需选择，“保持不变”则不修改）",
              "3. Non-Unicode Locale, Windows Display UI & TimeZone (Optional)",
              "3. 非 Unicode 防文字化け・Windows 表示言語・タイムゾーン（任意）",
            )}
          </div>

          <div className="grid grid-cols-1 gap-3 md:grid-cols-3">
            <div className="space-y-1.5">
              <div className="text-xs font-medium text-[#bac2de]">
                {t(
                  "非 Unicode 程序区域 (防乱码)",
                  "Non-Unicode System Locale",
                  "非 Unicode プログラムの言語",
                )}
              </div>
              <select
                value={settings.targetSystemLocale}
                onChange={(e) =>
                  onChangeSettings({ ...settings, targetSystemLocale: e.target.value })
                }
                className="w-full rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-2 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              >
                <option value="">
                  {t(
                    `保持当前不变 (${status?.systemLocaleName ?? "-"})`,
                    `Keep current (${status?.systemLocaleName ?? "-"})`,
                    `現在のまま維持 (${status?.systemLocaleName ?? "-"})`,
                  )}
                </option>
                <option value="zh-CN">
                  {t(
                    "简体中文 zh-CN (CP936 防 GBK 乱码 · 推荐)",
                    "Chinese Simplified zh-CN (CP936 for GBK apps)",
                    "中国語（簡体字）zh-CN (GBK 文字化け防止)",
                  )}
                </option>
                <option value="ja-JP">
                  {t(
                    "日语 ja-JP (CP932 防 Shift-JIS 乱码)",
                    "Japanese ja-JP (CP932 for Shift-JIS apps)",
                    "日本語 ja-JP (Shift-JIS 文字化け防止)",
                  )}
                </option>
                <option value="en-US">
                  {t(
                    "英语 en-US (CP1252 西欧代码页)",
                    "English en-US (CP1252)",
                    "英語 en-US (CP1252)",
                  )}
                </option>
              </select>
              <div className="text-[11px] text-[#7f849c]">
                {t("修改后需重启系统生效", "Requires reboot if changed", "変更時は再起動後に反映")}
              </div>
            </div>

            <div className="space-y-1.5">
              <div className="text-xs font-medium text-[#bac2de]">
                {t(
                  "Windows 系统界面显示语言",
                  "Windows Display Language",
                  "Windows の表示言語",
                )}
              </div>
              <select
                value={settings.targetDisplayLanguage}
                onChange={(e) =>
                  onChangeSettings({ ...settings, targetDisplayLanguage: e.target.value })
                }
                className="w-full rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-2 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              >
                <option value="">
                  {t(
                    `保持当前界面不变 (${status?.currentDisplayLanguage ?? "-"})`,
                    `Keep current UI (${status?.currentDisplayLanguage ?? "-"})`,
                    `現在の表示言語を維持 (${status?.currentDisplayLanguage ?? "-"})`,
                  )}
                </option>
                <option value="zh-CN">简体中文 (zh-CN)</option>
                <option value="en-US">English (United States, en-US)</option>
                <option value="ja-JP">日本語 (ja-JP)</option>
              </select>
              <div className="text-[11px] text-[#7f849c]">
                {t(
                  "修改后需注销或重启生效（请同时勾选上方对应语言包）",
                  "Requires sign-out/reboot (also select its language pack above)",
                  "変更時はサインアウト/再起動で反映（対応する言語パックも選択推奨）",
                )}
              </div>
            </div>

            <div className="space-y-1.5">
              <div className="text-xs font-medium text-[#bac2de]">
                {t(
                  "区域日期格式与时区",
                  "Regional Format & TimeZone",
                  "地域フォーマットとタイムゾーン",
                )}
              </div>
              <select
                value={settings.targetRegionPreset}
                onChange={(e) =>
                  onChangeSettings({ ...settings, targetRegionPreset: e.target.value })
                }
                className="w-full rounded-lg border border-[#45475a] bg-[#11111b] px-3 py-2 text-xs text-[#cdd6f4] outline-none focus:border-[#89b4fa]"
              >
                <option value="">
                  {t(
                    `保持当前不变 (${status?.cultureName ?? "-"})`,
                    `Keep current (${status?.cultureName ?? "-"})`,
                    `現在のまま維持 (${status?.cultureName ?? "-"})`,
                  )}
                </option>
                <option value="zh-CN">
                  {t(
                    "中国标准 (zh-CN · UTC+8 北京时间)",
                    "China (zh-CN · UTC+8 China Standard Time)",
                    "中国標準 (zh-CN · UTC+8 北京時間)",
                  )}
                </option>
                <option value="ja-JP">
                  {t(
                    "日本标准 (ja-JP · UTC+9 东京时间)",
                    "Japan (ja-JP · UTC+9 Tokyo Standard Time)",
                    "日本標準 (ja-JP · UTC+9 東京時間)",
                  )}
                </option>
                <option value="en-US">
                  {t(
                    "美国区域格式 (en-US · 不改时区)",
                    "United States Format (en-US · Keep TimeZone)",
                    "米国フォーマット (en-US · タイムゾーン維持)",
                  )}
                </option>
              </select>
              <div className="text-[11px] text-[#7f849c]">
                {t("执行后立即生效", "Takes effect immediately", "適用後すぐに反映")}
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
