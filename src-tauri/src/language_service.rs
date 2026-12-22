use crate::ai_cli::encode_powershell_command;
use crate::log_service::LogService;
use crate::models::{
    LanguageApplySummary, LanguageEnvironmentStatus, LanguageSettingsConfig, NetworkSettingsConfig,
};
use crate::process_runner::{find_executable, run_elevated, run_process};
use crate::win32_native;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;
use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ};
use winreg::RegKey;

#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetUserDefaultUILanguage() -> u16;
}

pub fn lcid_hex_to_tag(hex: &str) -> String {
    match hex.trim().to_ascii_lowercase().as_str() {
        "0804" => "zh-CN".to_string(),
        "0404" => "zh-TW".to_string(),
        "0c04" => "zh-HK".to_string(),
        "0409" => "en-US".to_string(),
        "0809" => "en-GB".to_string(),
        "0411" => "ja-JP".to_string(),
        "0412" => "ko-KR".to_string(),
        other if !other.is_empty() => format!("0x{other}"),
        _ => "Unknown".to_string(),
    }
}

pub fn tag_to_expected_lcid_hex(tag: &str) -> Option<&'static str> {
    match tag.trim().to_ascii_lowercase().as_str() {
        "zh-cn" => Some("0804"),
        "en-us" => Some("0409"),
        "ja-jp" => Some("0411"),
        _ => None,
    }
}

pub fn is_simplified_chinese_tag(tag: &str) -> bool {
    let low = tag.trim().to_ascii_lowercase();
    low == "zh-cn" || low.starts_with("zh-hans")
}

pub fn is_english_tag(tag: &str) -> bool {
    let low = tag.trim().to_ascii_lowercase();
    low == "en" || low.starts_with("en-")
}

pub fn is_japanese_tag(tag: &str) -> bool {
    let low = tag.trim().to_ascii_lowercase();
    low == "ja" || low.starts_with("ja-")
}

pub fn matches_target_lang(tag: &str, target: &str) -> bool {
    match target.trim().to_ascii_lowercase().as_str() {
        "zh-cn" => is_simplified_chinese_tag(tag),
        "en-us" => is_english_tag(tag),
        "ja-jp" => is_japanese_tag(tag),
        _ => false,
    }
}

pub fn evaluate_ime_order(user_languages: &[String]) -> (bool, bool) {
    let has_zh = user_languages.iter().any(|t| is_simplified_chinese_tag(t));
    let en_first = user_languages
        .first()
        .map(|t| is_english_tag(t))
        .unwrap_or(false);
    (has_zh, en_first)
}

fn read_reg_multi_or_single(key: &RegKey, name: &str) -> Vec<String> {
    if let Ok(vec_val) = key.get_value::<Vec<String>, _>(name) {
        return vec_val
            .into_iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
    }
    if let Ok(single) = key.get_value::<String, _>(name) {
        let trimmed = single.trim().to_string();
        if !trimmed.is_empty() {
            return vec![trimmed];
        }
    }
    Vec::new()
}

pub fn inspect_language_status() -> LanguageEnvironmentStatus {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);

    let edition_id = hklm
        .open_subkey_with_flags(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<String, _>("EditionID").ok())
        .unwrap_or_else(|| "Unknown".to_string());
    let is_single_language_edition = edition_id.eq_ignore_ascii_case("CoreSingleLanguage");

    let mut installed_language_packs = Vec::new();
    if let Ok(mui_key) = hklm.open_subkey_with_flags(
        r"SYSTEM\CurrentControlSet\Control\MUI\UILanguages",
        KEY_READ,
    ) {
        for sub in mui_key.enum_keys().flatten() {
            installed_language_packs.push(sub);
        }
    }
    let zh_cn_pack_installed = installed_language_packs
        .iter()
        .any(|t| is_simplified_chinese_tag(t));
    let en_us_pack_installed = installed_language_packs
        .iter()
        .any(|t| is_english_tag(t));
    let ja_jp_pack_installed = installed_language_packs
        .iter()
        .any(|t| is_japanese_tag(t));

    let system_locale_lcid_hex = hklm
        .open_subkey_with_flags(r"SYSTEM\CurrentControlSet\Control\Nls\Language", KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<String, _>("Default").ok())
        .unwrap_or_default();
    let non_unicode_is_chinese = system_locale_lcid_hex.trim().eq_ignore_ascii_case("0804");
    let locale_tag = lcid_hex_to_tag(&system_locale_lcid_hex);
    let system_locale_name = if system_locale_lcid_hex.is_empty() {
        "Unknown".to_string()
    } else {
        format!("{locale_tag} ({})", system_locale_lcid_hex.trim())
    };

    let user_languages = hkcu
        .open_subkey_with_flags(r"Control Panel\International\User Profile", KEY_READ)
        .map(|k| read_reg_multi_or_single(&k, "Languages"))
        .unwrap_or_default();
    let (chinese_ime_installed, english_input_first) = evaluate_ime_order(&user_languages);
    let english_keyboard_installed = user_languages.iter().any(|t| is_english_tag(t));
    let japanese_ime_installed = user_languages.iter().any(|t| is_japanese_tag(t));

    #[cfg(windows)]
    let active_ui_hex = format!("{:04x}", unsafe { GetUserDefaultUILanguage() });
    #[cfg(not(windows))]
    let active_ui_hex = "0409".to_string();

    let active_ui_tag = lcid_hex_to_tag(&active_ui_hex);

    let pending_ui = hkcu
        .open_subkey_with_flags(r"Control Panel\Desktop", KEY_READ)
        .map(|k| {
            let mut p = read_reg_multi_or_single(&k, "PreferredUILanguagesPending");
            if p.is_empty() {
                p = read_reg_multi_or_single(&k, "PreferredUILanguages");
            }
            p
        })
        .unwrap_or_default();

    let pending_first = pending_ui.first().cloned();
    let active_is_zh = is_simplified_chinese_tag(&active_ui_tag);
    let pending_is_zh = pending_first
        .as_deref()
        .map(is_simplified_chinese_tag)
        .unwrap_or(false);
    let display_language_is_chinese = active_is_zh || pending_is_zh;

    let current_display_language = match pending_first {
        Some(ref p_tag) if !p_tag.eq_ignore_ascii_case(&active_ui_tag)
            && !(active_is_zh && is_simplified_chinese_tag(p_tag)) =>
        {
            format!("{active_ui_tag} → {p_tag}")
        }
        _ => active_ui_tag,
    };

    let culture_name = hkcu
        .open_subkey_with_flags(r"Control Panel\International", KEY_READ)
        .ok()
        .and_then(|k| k.get_value::<String, _>("LocaleName").ok())
        .unwrap_or_else(|| "Unknown".to_string());

    let time_zone_id = hklm
        .open_subkey_with_flags(
            r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation",
            KEY_READ,
        )
        .ok()
        .and_then(|k| k.get_value::<String, _>("TimeZoneKeyName").ok())
        .unwrap_or_else(|| "Unknown".to_string());

    let region_and_timezone_is_china = culture_name.to_ascii_lowercase().starts_with("zh-")
        && time_zone_id.eq_ignore_ascii_case("China Standard Time");

    LanguageEnvironmentStatus {
        edition_id,
        is_single_language_edition,
        installed_language_packs,
        zh_cn_pack_installed,
        en_us_pack_installed,
        ja_jp_pack_installed,
        current_display_language,
        display_language_is_chinese,
        user_languages,
        chinese_ime_installed,
        english_keyboard_installed,
        japanese_ime_installed,
        english_input_first,
        system_locale_lcid_hex,
        system_locale_name,
        non_unicode_is_chinese,
        culture_name,
        time_zone_id,
        region_and_timezone_is_china,
    }
}

fn resolve_windows_powershell_51() -> Result<String, String> {
    let sys_root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".to_string());
    let candidate = PathBuf::from(&sys_root)
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    if candidate.is_file() {
        return Ok(candidate.to_string_lossy().to_string());
    }
    find_executable("powershell").ok_or_else(|| {
        "未找到 Windows PowerShell 5.1 (powershell.exe)，无法调用系统语言管理模块。".to_string()
    })
}

pub fn build_elevated_language_script(
    packs_to_install: &[&str],
    target_system_locale: Option<&str>,
    target_sys_preferred_ui: Option<&str>,
    target_timezone_id: Option<&str>,
    network: &NetworkSettingsConfig,
    log_file_path: &str,
) -> String {
    let escaped_log = log_file_path.replace('\'', "''");
    let mut lines = Vec::new();
    lines.push("$ErrorActionPreference = 'Stop'".to_string());
    lines.push("$ProgressPreference = 'SilentlyContinue'".to_string());
    lines.push(format!("$LogFile = '{escaped_log}'"));
    lines.push(
        r#"function Write-WocowLog([string]$msg) {
    $ts = (Get-Date).ToString('HH:mm:ss')
    $line = "[$ts] $msg`r`n"
    [System.IO.File]::AppendAllText($LogFile, $line, [System.Text.UTF8Encoding]::new($false))
    Write-Output $msg
}"#
        .to_string(),
    );

    if network.enable_proxy && !network.proxy_url.trim().is_empty() {
        let p = network.proxy_url.trim().replace('\'', "''");
        lines.push(format!(
            "$env:HTTP_PROXY = '{p}'; $env:HTTPS_PROXY = '{p}'"
        ));
    }

    lines.push("try {".to_string());

    if !packs_to_install.is_empty() {
        lines.push(
            r#"    $wuauserv = Get-Service -Name wuauserv -ErrorAction SilentlyContinue
    if ($wuauserv -and $wuauserv.StartType -eq 'Disabled') {
        Write-WocowLog '检测到 Windows Update 服务被禁用，正在临时恢复为手动启动...'
        Set-Service -Name wuauserv -StartupType Manual -ErrorAction SilentlyContinue
    }
    if (-not (Get-Command Install-Language -ErrorAction SilentlyContinue)) {
        throw '当前 Windows 版本不支持 Install-Language 命令（需 Windows 10 2004+ 或 Windows 11）。'
    }"#
            .to_string(),
        );
        for pack in packs_to_install {
            let safe_pack = pack.replace('\'', "");
            lines.push(format!(
                "    Write-WocowLog '正在通过 Windows Update 下载并安装系统语言包 ({safe_pack})，首次下载可能需要 2~5 分钟...'"
            ));
            lines.push(format!(
                "    Install-Language -Language '{safe_pack}' -ErrorAction Stop | Out-Null"
            ));
            lines.push(format!(
                "    Write-WocowLog '系统语言包 ({safe_pack}) 及字体/基础输入词库安装完成。'"
            ));
        }
    }

    if let Some(sys_locale) = target_system_locale {
        let safe_loc = sys_locale.replace('\'', "");
        lines.push(format!(
            "    Write-WocowLog '正在将非 Unicode 程序系统区域 (System Locale) 设置为 {safe_loc}...'"
        ));
        lines.push(format!(
            "    Set-WinSystemLocale -SystemLocale '{safe_loc}' -ErrorAction Stop"
        ));
        lines.push(format!(
            "    Write-WocowLog '非 Unicode 程序区域已设为 {safe_loc}（重启后生效）。'"
        ));
    }

    if let Some(ui_lang) = target_sys_preferred_ui {
        let safe_ui = ui_lang.replace('\'', "");
        lines.push(format!(
            r#"    if (Get-Command Set-SystemPreferredUILanguage -ErrorAction SilentlyContinue) {{
        Write-WocowLog '正在将系统首选显示语言设置为 {safe_ui}...'
        Set-SystemPreferredUILanguage -Language '{safe_ui}' -ErrorAction Stop
        Write-WocowLog '系统首选显示语言已设置为 {safe_ui}。'
    }}"#
        ));
    }

    if let Some(tz) = target_timezone_id {
        let safe_tz = tz.replace('\'', "''");
        lines.push(format!(
            "    Write-WocowLog '正在将系统时区切换为 {safe_tz}...'"
        ));
        lines.push(format!(
            "    Set-TimeZone -Id '{safe_tz}' -ErrorAction Stop"
        ));
        lines.push(format!(
            "    Write-WocowLog '系统时区已切换为 {safe_tz}。'"
        ));
    }

    lines.push("    Write-WocowLog 'WOCOW_ELEVATED_OK'".to_string());
    lines.push("} catch {".to_string());
    lines.push("    Write-WocowLog (\"ERROR: \" + $_.Exception.Message)".to_string());
    lines.push("    exit 1".to_string());
    lines.push("}".to_string());

    lines.join("\n")
}

pub fn build_user_language_script(
    add_en_us: bool,
    add_zh_cn: bool,
    add_ja_jp: bool,
    keep_english_first: bool,
    target_display_language: Option<&str>,
    preserve_active_ui_tag: &str,
    target_region: Option<(&str, u32)>,
) -> String {
    let mut lines = Vec::new();
    lines.push("$ErrorActionPreference = 'Stop'".to_string());
    lines.push("$ProgressPreference = 'SilentlyContinue'".to_string());

    let touch_ime = add_en_us || add_zh_cn || add_ja_jp;
    if touch_ime {
        let b_en = if add_en_us { "$true" } else { "$false" };
        let b_zh = if add_zh_cn { "$true" } else { "$false" };
        let b_ja = if add_ja_jp { "$true" } else { "$false" };
        let b_en_first = if keep_english_first { "$true" } else { "$false" };

        lines.push(format!(
            r#"Write-Output '正在更新当前账户键盘与多语言输入法列表...'
$addEn = {b_en}
$addZh = {b_zh}
$addJa = {b_ja}
$enFirst = {b_en_first}

$curList = @(Get-WinUserLanguageList)
$prevOverride = $null
try {{ $prevOverride = Get-WinUILanguageOverride -ErrorAction SilentlyContinue }} catch {{}}

$enItem = $curList | Where-Object {{ $_.LanguageTag -match '^en(-|$)' }} | Select-Object -First 1
if (-not $enItem -and ($addEn -or $enFirst)) {{
    $enItem = (New-WinUserLanguageList 'en-US')[0]
}}

$zhItem = $curList | Where-Object {{ $_.LanguageTag -match '^zh-(CN|Hans)' }} | Select-Object -First 1
if (-not $zhItem -and $addZh) {{
    $zhItem = (New-WinUserLanguageList 'zh-CN')[0]
}}
if ($zhItem) {{
    $pinyinTip = '0804:{{81D4E9C9-1D3B-41BC-9E6C-4B40BF79E35E}}{{FA550B04-5AD7-411F-A5AC-CA038EC515D7}}'
    if (-not ($zhItem.InputMethodTips -contains $pinyinTip)) {{
        $zhItem.InputMethodTips.Add($pinyinTip)
    }}
}}

$jaItem = $curList | Where-Object {{ $_.LanguageTag -match '^ja(-|$)' }} | Select-Object -First 1
if (-not $jaItem -and $addJa) {{
    $jaItem = (New-WinUserLanguageList 'ja-JP')[0]
}}
if ($jaItem) {{
    $jaTip = '0411:{{03B5835F-F03C-411B-9CE2-AA23E1171E36}}{{A76C93D9-5523-4E90-AAFA-4DB112F9AC76}}'
    if (-not ($jaItem.InputMethodTips -contains $jaTip)) {{
        $jaItem.InputMethodTips.Add($jaTip)
    }}
}}

$ordered = New-Object System.Collections.Generic.List[object]
if ($enFirst -and $enItem) {{
    $ordered.Add($enItem)
}}

foreach ($existing in $curList) {{
    $tag = $existing.LanguageTag
    if ($tag -match '^en(-|$)') {{
        if (-not $enFirst -and $enItem -and -not ($ordered | Where-Object {{ $_.LanguageTag -eq $enItem.LanguageTag }})) {{
            $ordered.Add($enItem)
        }}
    }} elseif ($tag -match '^zh-(CN|Hans)') {{
        if ($zhItem -and -not ($ordered | Where-Object {{ $_.LanguageTag -eq $zhItem.LanguageTag }})) {{
            $ordered.Add($zhItem)
        }}
    }} elseif ($tag -match '^ja(-|$)') {{
        if ($jaItem -and -not ($ordered | Where-Object {{ $_.LanguageTag -eq $jaItem.LanguageTag }})) {{
            $ordered.Add($jaItem)
        }}
    }} else {{
        $ordered.Add($existing)
    }}
}}

if ($enItem -and -not ($ordered | Where-Object {{ $_.LanguageTag -eq $enItem.LanguageTag }})) {{
    $ordered.Add($enItem)
}}
if ($zhItem -and -not ($ordered | Where-Object {{ $_.LanguageTag -eq $zhItem.LanguageTag }})) {{
    $ordered.Add($zhItem)
}}
if ($jaItem -and -not ($ordered | Where-Object {{ $_.LanguageTag -eq $jaItem.LanguageTag }})) {{
    $ordered.Add($jaItem)
}}

if ($ordered.Count -gt 0) {{
    $newList = New-WinUserLanguageList $ordered[0].LanguageTag
    $newList[0] = $ordered[0]
    for ($i = 1; $i -lt $ordered.Count; $i++) {{
        $newList.Add($ordered[$i])
    }}
    Set-WinUserLanguageList -LanguageList $newList -Force
    $joined = ($newList | ForEach-Object {{ $_.LanguageTag }}) -join ' -> '
    Write-Output "输入法与键盘顺序已更新: $joined"
}}"#
        ));
    }

    if let Some(ui_lang) = target_display_language {
        let safe_ui = ui_lang.replace('\'', "");
        lines.push(format!(
            r#"Write-Output '正在将当前账户 Windows 界面显示语言设置为 {safe_ui}...'
Set-WinUILanguageOverride -Language '{safe_ui}'
Write-Output '当前账户界面显示语言已设为 {safe_ui}（注销或重启后生效）。'"#
        ));
    } else if touch_ime {
        let fallback_ui = preserve_active_ui_tag.replace('\'', "");
        lines.push(format!(
            r#"$ovTag = if ($prevOverride -is [System.Globalization.CultureInfo]) {{ $prevOverride.Name }} elseif ($prevOverride) {{ ([string]$prevOverride).Trim() }} else {{ '' }}
if ($ovTag) {{
    Set-WinUILanguageOverride -Language $ovTag -ErrorAction SilentlyContinue
}} elseif ('{fallback_ui}' -match '^(zh-CN|en-US|en-GB|ja-JP)$' -and $ordered.Count -gt 0 -and $ordered[0].LanguageTag -notmatch ('^' + ('{fallback_ui}'.Split('-')[0]))) {{
    Set-WinUILanguageOverride -Language '{fallback_ui}' -ErrorAction SilentlyContinue
}}"#
        ));
    }

    if let Some((culture_tag, geo_id)) = target_region {
        let safe_culture = culture_tag.replace('\'', "");
        lines.push(format!(
            r#"Write-Output '正在设置当前账户区域格式 ({safe_culture}) 与地理位置 (GeoId={geo_id})...'
Set-Culture -CultureInfo '{safe_culture}'
Set-WinHomeLocation -GeoId {geo_id}
Write-Output '区域格式已更新为 {safe_culture}。'"#
        ));
    }

    lines.join("\n")
}

pub async fn apply_language_settings(
    settings: &LanguageSettingsConfig,
    network: &NetworkSettingsConfig,
    log: &LogService,
) -> Result<LanguageApplySummary, String> {
    let any_action = settings.install_zh_cn_pack
        || settings.install_en_us_pack
        || settings.install_ja_jp_pack
        || settings.add_zh_cn_ime
        || settings.add_en_us_keyboard
        || settings.add_ja_jp_ime
        || !settings.target_system_locale.trim().is_empty()
        || !settings.target_display_language.trim().is_empty()
        || !settings.target_region_preset.trim().is_empty();

    if !any_action {
        return Err("请至少勾选一项需要执行的系统语言包、输入法或区域配置。".to_string());
    }

    let ps51 = resolve_windows_powershell_51()?;
    let before = inspect_language_status();

    let mut applied_immediately = Vec::new();
    let mut pending_signout_or_reboot = Vec::new();
    let mut warnings = Vec::new();
    let mut requires_reboot = false;
    let mut requires_signout = false;

    let mut packs_to_install: Vec<&str> = Vec::new();
    if settings.install_zh_cn_pack {
        if before.zh_cn_pack_installed {
            applied_immediately.push("简体中文语言包 (zh-CN) 已就绪".to_string());
        } else {
            packs_to_install.push("zh-CN");
        }
    }
    if settings.install_en_us_pack {
        if before.en_us_pack_installed {
            applied_immediately.push("英语语言包 (en-US) 已就绪".to_string());
        } else {
            packs_to_install.push("en-US");
        }
    }
    if settings.install_ja_jp_pack {
        if before.ja_jp_pack_installed {
            applied_immediately.push("日语语言包 (ja-JP) 已就绪".to_string());
        } else {
            packs_to_install.push("ja-JP");
        }
    }

    let target_locale_raw = settings.target_system_locale.trim();
    let need_system_locale: Option<&str> = match tag_to_expected_lcid_hex(target_locale_raw) {
        Some(expected_hex) => {
            if before
                .system_locale_lcid_hex
                .trim()
                .eq_ignore_ascii_case(expected_hex)
            {
                applied_immediately
                    .push(format!("非 Unicode 程序区域已是 {target_locale_raw}"));
                None
            } else {
                Some(target_locale_raw)
            }
        }
        None => None,
    };

    let target_ui_raw = settings.target_display_language.trim();
    let effective_target_ui: Option<&str> = if target_ui_raw.is_empty() {
        None
    } else if before.is_single_language_edition
        && !matches_target_lang(&before.current_display_language, target_ui_raw)
    {
        let msg = format!(
            "检测到当前系统为单语言版 ({})，Windows 限制切换系统界面语言至 {target_ui_raw}，已自动跳过界面切换，其余语言包与输入法正常执行。",
            before.edition_id
        );
        log.warn("Language", &msg);
        warnings.push(msg);
        None
    } else if matches_target_lang(&before.current_display_language, target_ui_raw) {
        applied_immediately.push(format!("系统界面显示语言已是 {target_ui_raw}"));
        None
    } else {
        Some(target_ui_raw)
    };

    let (target_region_tuple, target_tz_opt): (Option<(&str, u32)>, Option<&str>) =
        match settings.target_region_preset.trim().to_ascii_lowercase().as_str() {
            "zh-cn" => (Some(("zh-CN", 45)), Some("China Standard Time")),
            "ja-jp" => (Some(("ja-JP", 122)), Some("Tokyo Standard Time")),
            "en-us" => (Some(("en-US", 244)), None),
            _ => (None, None),
        };

    let need_timezone = target_tz_opt.filter(|tz| !before.time_zone_id.eq_ignore_ascii_case(tz));

    // 1. Machine-level elevated batch (single UAC prompt)
    if !packs_to_install.is_empty()
        || need_system_locale.is_some()
        || effective_target_ui.is_some()
        || need_timezone.is_some()
    {
        let temp_dir = std::env::temp_dir().join("WocowWinKit");
        fs::create_dir_all(&temp_dir).map_err(|e| e.to_string())?;
        let log_file = temp_dir.join(format!(
            "lang-elevated-{}.log",
            uuid::Uuid::new_v4().simple()
        ));
        let _ = fs::write(&log_file, b"");
        let log_file_str = log_file.to_string_lossy().to_string();

        let script = build_elevated_language_script(
            &packs_to_install,
            need_system_locale,
            effective_target_ui,
            need_timezone,
            network,
            &log_file_str,
        );
        let encoded = encode_powershell_command(&script);

        let exit_code = if win32_native::is_running_as_administrator() {
            log.emit_status("正在执行机器级多国语言包与系统区域配置...");
            let res = run_process(
                &ps51,
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-EncodedCommand",
                    &encoded,
                ],
                None,
                Some((log, "lang-admin")),
                None,
            )
            .await?;
            res.exit_code
        } else {
            log.info(
                "Language",
                "正在按需请求 UAC 管理员权限执行语言包下载与机器级区域设置...",
            );
            log.emit_status("请在弹出的 UAC 窗口中允许管理员授权...");
            let ps_args = format!(
                "-NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {encoded}"
            );
            let mut elev_fut = Box::pin(run_elevated(ps51.clone(), ps_args));
            let mut seen_lines = 0usize;
            let mut ticker = tokio::time::interval(Duration::from_millis(450));

            let code = loop {
                tokio::select! {
                    res = &mut elev_fut => {
                        break res?;
                    }
                    _ = ticker.tick() => {
                        if let Ok(content) = fs::read_to_string(&log_file) {
                            let lines: Vec<&str> = content.lines().collect();
                            while seen_lines < lines.len() {
                                let line = lines[seen_lines].trim();
                                seen_lines += 1;
                                if !line.is_empty() && !line.contains("WOCOW_ELEVATED_OK") {
                                    log.info("Language", line);
                                    log.emit_status(line.to_string());
                                }
                            }
                        }
                    }
                }
            };

            if let Ok(content) = fs::read_to_string(&log_file) {
                for line in content.lines().skip(seen_lines) {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && !trimmed.contains("WOCOW_ELEVATED_OK") {
                        if trimmed.contains("ERROR:") {
                            log.error("Language", trimmed);
                        } else {
                            log.info("Language", trimmed);
                        }
                    }
                }
            }
            let _ = fs::remove_file(&log_file);
            code
        };

        if exit_code != 0 {
            return Err(format!(
                "机器级语言/区域配置执行失败 (ExitCode={exit_code})，请查看日志确认 Windows Update 网络状态或 UAC 授权。"
            ));
        }

        if !packs_to_install.is_empty() {
            applied_immediately.push(format!(
                "已下载并安装系统语言包: {}",
                packs_to_install.join(", ")
            ));
        }
        if let Some(tz) = need_timezone {
            applied_immediately.push(format!("系统时区已切换为 {tz}"));
        }
        if let Some(loc) = need_system_locale {
            requires_reboot = true;
            pending_signout_or_reboot
                .push(format!("非 Unicode 程序区域已设为 {loc}（需重启系统后生效）"));
        }
        if effective_target_ui.is_some() {
            requires_signout = true;
        }
    }

    // 2. User-level operations (current user's HKCU session)
    let need_ime_change = (settings.add_en_us_keyboard && !before.english_keyboard_installed)
        || (settings.add_zh_cn_ime && !before.chinese_ime_installed)
        || (settings.add_ja_jp_ime && !before.japanese_ime_installed)
        || (settings.keep_english_input_first && !before.english_input_first);

    let need_region_change = target_region_tuple
        .filter(|(c_tag, _)| !matches_target_lang(&before.culture_name, c_tag));

    if (settings.add_en_us_keyboard || settings.add_zh_cn_ime || settings.add_ja_jp_ime)
        && !need_ime_change
    {
        applied_immediately.push(format!(
            "键盘与输入法列表已就绪 ({})",
            before.user_languages.join(" → ")
        ));
    }

    if need_ime_change || effective_target_ui.is_some() || need_region_change.is_some() {
        log.emit_status("正在写入当前账户多语言输入法与偏好设置...");
        let active_base_tag = before
            .current_display_language
            .split_whitespace()
            .next()
            .unwrap_or("en-US");
        let user_script = build_user_language_script(
            settings.add_en_us_keyboard && need_ime_change,
            settings.add_zh_cn_ime && need_ime_change,
            settings.add_ja_jp_ime && need_ime_change,
            settings.keep_english_input_first,
            effective_target_ui,
            active_base_tag,
            need_region_change,
        );
        let encoded_user = encode_powershell_command(&user_script);
        let res = run_process(
            &ps51,
            &[
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-EncodedCommand",
                &encoded_user,
            ],
            None,
            Some((log, "lang-user")),
            None,
        )
        .await?;

        if !res.success() {
            return Err(format!(
                "当前用户输入法/语言设置失败 (ExitCode={}): {}",
                res.exit_code, res.stderr
            ));
        }

        let updated = inspect_language_status();
        if need_ime_change {
            applied_immediately.push(format!(
                "已更新键盘与输入法列表 ({}，按 Win+Space 切换)",
                updated.user_languages.join(" → ")
            ));
        }
        if let Some((c_tag, _)) = need_region_change {
            applied_immediately.push(format!("已将当前用户日期/数字区域格式设为 {c_tag}"));
        }
        if let Some(ui_tag) = effective_target_ui {
            requires_signout = true;
            pending_signout_or_reboot.push(format!(
                "Windows 界面显示语言已设为 {ui_tag}（需注销或重启后生效）"
            ));
        }

        log.success("Language", "多国语言与区域配置流程执行完成。");
        log.emit_status("多国语言与区域配置完成");

        return Ok(LanguageApplySummary {
            applied_immediately,
            pending_signout_or_reboot,
            requires_reboot,
            requires_signout,
            warnings,
            status: updated,
        });
    }

    let after = inspect_language_status();
    log.success("Language", "多国语言与区域配置流程执行完成。");
    log.emit_status("多国语言与区域配置完成");

    Ok(LanguageApplySummary {
        applied_immediately,
        pending_signout_or_reboot,
        requires_reboot,
        requires_signout,
        warnings,
        status: after,
    })
}

pub fn initiate_system_restart(log: &LogService) -> Result<(), String> {
    log.warn("Language", "用户确认立即重启 Windows 以应用语言与区域设置...");
    std::process::Command::new("shutdown.exe")
        .args([
            "/r",
            "/t",
            "3",
            "/c",
            "WocowWinKit: 正在重启 Windows 以完成系统语言与区域设置...",
        ])
        .spawn()
        .map_err(|e| format!("调用 shutdown.exe 重启失败: {e}"))?;
    Ok(())
}
