use std::fs;
use std::path::Path;
use windows::core::{GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::AddFontResourceW;
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::Storage::FileSystem::{
    GetFileAttributesW, SetFileAttributesW, FILE_ATTRIBUTE_READONLY, FILE_ATTRIBUTE_REPARSE_POINT,
    INVALID_FILE_ATTRIBUTES,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Threading::{
    GetCurrentProcess, GetExitCodeProcess, OpenProcessToken, WaitForSingleObject, INFINITE,
};
use windows::Win32::UI::Shell::{
    SHChangeNotify, SHGetKnownFolderPath, SHSetKnownFolderPath, ShellExecuteExW,
    KF_FLAG_DEFAULT, KF_FLAG_DONT_VERIFY, SEE_MASK_NOCLOSEPROCESS, SHCNE_ASSOCCHANGED,
    SHCNE_UPDATEDIR, SHCNF_IDLIST, SHCNF_PATHW, SHELLEXECUTEINFOW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, SW_HIDE, WM_FONTCHANGE,
};
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE};
use winreg::RegKey;

pub const FOLDER_DESKTOP: GUID = GUID::from_u128(0xB4BFCC3A_DB2C_424C_B029_7FE99A87C641);
pub const FOLDER_DOCUMENTS: GUID = GUID::from_u128(0xFDD39AD0_238F_46AF_ADB4_6C85480369C7);
pub const FOLDER_DOWNLOADS: GUID = GUID::from_u128(0x374DE290_123F_4565_9164_39C4925E467B);
pub const FOLDER_PICTURES: GUID = GUID::from_u128(0x33E28130_4E1E_4676_835A_98395C3BC3BB);
pub const FOLDER_MUSIC: GUID = GUID::from_u128(0x4BD8D571_6D19_48D3_BE97_422220080E43);
pub const FOLDER_VIDEOS: GUID = GUID::from_u128(0x18989B1D_99B5_455B_841C_AB7C74E4DDFC);
pub const FOLDER_FAVORITES: GUID = GUID::from_u128(0x1777F761_68AD_4D8A_87BD_30B759FA33DD);
pub const FOLDER_LINKS: GUID = GUID::from_u128(0xBFB9D5E0_C6A9_404C_B2B2_AE6DB6AF4968);
pub const FOLDER_SAVED_GAMES: GUID = GUID::from_u128(0x4C5C32FF_BB9D_43B0_B5B4_2D72E54EAAA4);
pub const FOLDER_CONTACTS: GUID = GUID::from_u128(0x56784854_C6CB_462B_8169_88E350ACB882);
pub const FOLDER_SEARCHES: GUID = GUID::from_u128(0x7D1D3A04_DEBB_4115_95CF_2F29DA2920DA);
pub const FOLDER_OBJECTS_3D: GUID = GUID::from_u128(0x31C0DD25_9439_4F12_BF41_7FF4C38EA822);

const FONTS_REG_PATH: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";

pub fn is_running_as_administrator() -> bool {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = std::mem::size_of::<TOKEN_ELEVATION>() as u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elevation as *mut _ as *mut _),
            size,
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

pub fn get_known_folder_path(folder_id: &GUID) -> Option<String> {
    unsafe {
        let ptr = SHGetKnownFolderPath(folder_id, KF_FLAG_DONT_VERIFY, None).ok()?;
        let s = ptr.to_string().ok();
        CoTaskMemFree(Some(ptr.0 as *const _));
        s
    }
}

pub fn set_known_folder_path(folder_id: &GUID, new_path: &str) -> Result<(), String> {
    let wide = HSTRING::from(new_path);
    unsafe {
        SHSetKnownFolderPath(folder_id, KF_FLAG_DEFAULT.0 as u32, None, PCWSTR(wide.as_ptr()))
            .map_err(|e| format!("SHSetKnownFolderPath 失败: {e}"))
    }
}

pub fn notify_shell_changed(changed_dir: Option<&str>) {
    unsafe {
        if let Some(dir) = changed_dir {
            if !dir.trim().is_empty() {
                let wide = HSTRING::from(dir);
                SHChangeNotify(
                    SHCNE_UPDATEDIR,
                    SHCNF_PATHW,
                    Some(wide.as_ptr() as *const _),
                    None,
                );
            }
        }
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}

pub fn is_reparse_point(path: &Path) -> bool {
    let wide = HSTRING::from(path.as_os_str());
    unsafe {
        let attrs = GetFileAttributesW(PCWSTR(wide.as_ptr()));
        attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_REPARSE_POINT.0) != 0
    }
}

pub fn copy_file_attributes(src: &Path, dst: &Path) {
    let src_w = HSTRING::from(src.as_os_str());
    let dst_w = HSTRING::from(dst.as_os_str());
    unsafe {
        let attrs = GetFileAttributesW(PCWSTR(src_w.as_ptr()));
        if attrs != INVALID_FILE_ATTRIBUTES {
            let _ = SetFileAttributesW(PCWSTR(dst_w.as_ptr()), windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(attrs));
        }
    }
}

pub fn mark_dir_readonly_for_desktop_ini(dir: &Path) {
    let dir_w = HSTRING::from(dir.as_os_str());
    unsafe {
        let attrs = GetFileAttributesW(PCWSTR(dir_w.as_ptr()));
        if attrs != INVALID_FILE_ATTRIBUTES {
            let new_attrs = attrs | FILE_ATTRIBUTE_READONLY.0;
            let _ = SetFileAttributesW(
                PCWSTR(dir_w.as_ptr()),
                windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(new_attrs),
            );
        }
    }
}

pub fn run_elevated_blocking(file: &str, args: &str) -> Result<i32, String> {
    let verb = HSTRING::from("runas");
    let file_w = HSTRING::from(file);
    let args_w = HSTRING::from(args);

    unsafe {
        let mut sei = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            hwnd: HWND::default(),
            lpVerb: PCWSTR(verb.as_ptr()),
            lpFile: PCWSTR(file_w.as_ptr()),
            lpParameters: PCWSTR(args_w.as_ptr()),
            nShow: SW_HIDE.0,
            ..Default::default()
        };

        ShellExecuteExW(&mut sei).map_err(|e| format!("UAC 提权启动失败（用户可能取消了授权）: {e}"))?;

        if sei.hProcess.is_invalid() {
            return Ok(0);
        }

        WaitForSingleObject(sei.hProcess, INFINITE);
        let mut exit_code: u32 = 0;
        let _ = GetExitCodeProcess(sei.hProcess, &mut exit_code);
        let _ = CloseHandle(sei.hProcess);
        Ok(exit_code as i32)
    }
}

pub fn get_font_display_name(font_path: &Path) -> String {
    if let Ok(data) = fs::read(font_path) {
        if let Ok(face) = ttf_parser::Face::parse(&data, 0) {
            let mut full_name: Option<String> = None;
            let mut family: Option<String> = None;
            let mut subfamily: Option<String> = None;

            for name in face.names() {
                if !name.is_unicode() {
                    continue;
                }
                if let Some(val) = name.to_string() {
                    let trimmed = val.trim().to_string();
                    if trimmed.is_empty() {
                        continue;
                    }
                    match name.name_id {
                        4 if full_name.is_none() => full_name = Some(trimmed),
                        1 if family.is_none() => family = Some(trimmed),
                        2 if subfamily.is_none() => subfamily = Some(trimmed),
                        _ => {}
                    }
                }
            }

            if let Some(full) = full_name {
                return full;
            }
            if let Some(fam) = family {
                if let Some(sub) = subfamily {
                    if !sub.eq_ignore_ascii_case("Regular")
                        && !fam.to_ascii_lowercase().contains(&sub.to_ascii_lowercase())
                    {
                        return format!("{fam} {sub}");
                    }
                }
                return fam;
            }
        }
    }

    font_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Font".to_string())
}

pub fn install_machine_font(source_font_path: &Path) -> Result<String, String> {
    let file_name = source_font_path
        .file_name()
        .ok_or("无效的字体文件名")?
        .to_string_lossy()
        .to_string();

    let ext = source_font_path
        .extension()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    let suffix = if ext == "otf" {
        " (OpenType)"
    } else {
        " (TrueType)"
    };
    let display_name = format!("{}{}", get_font_display_name(source_font_path), suffix);

    let win_dir = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".to_string());
    let dest_path = Path::new(&win_dir).join("Fonts").join(&file_name);

    let need_copy = match (fs::metadata(source_font_path), fs::metadata(&dest_path)) {
        (Ok(src_m), Ok(dst_m)) => src_m.len() != dst_m.len(),
        _ => true,
    };

    if need_copy {
        fs::copy(source_font_path, &dest_path)
            .map_err(|e| format!("复制字体到 C:\\Windows\\Fonts 失败: {e}"))?;
    }

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let key = hklm
        .open_subkey_with_flags(FONTS_REG_PATH, KEY_WRITE)
        .map_err(|e| format!("无法打开 HKLM 字体注册表键（需要管理员权限）: {e}"))?;
    key.set_value(&display_name, &file_name)
        .map_err(|e| format!("写入字体注册表失败: {e}"))?;

    let dest_w = HSTRING::from(dest_path.as_os_str());
    unsafe {
        AddFontResourceW(PCWSTR(dest_w.as_ptr()));
    }

    Ok(display_name)
}

pub fn broadcast_font_change() {
    unsafe {
        let mut _result = 0usize;
        let _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_FONTCHANGE,
            WPARAM(0),
            LPARAM(0),
            SMTO_ABORTIFHUNG,
            3000,
            Some(&mut _result),
        );
    }
}

pub fn is_font_registered_in_hklm(name_fragment: &str) -> bool {
    let needle = name_fragment.to_ascii_lowercase();
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(key) = hklm.open_subkey_with_flags(FONTS_REG_PATH, KEY_READ) else {
        return false;
    };

    for item in key.enum_values().flatten() {
        let (val_name, reg_val) = item;
        if val_name.to_ascii_lowercase().contains(&needle) {
            return true;
        }
        let val_str = reg_val.to_string().to_ascii_lowercase();
        if val_str.contains(&needle) {
            return true;
        }
    }
    false
}

pub fn run_elevated_font_worker(font_dir: &str) -> i32 {
    let dir = Path::new(font_dir);
    if !dir.exists() {
        return 2;
    }

    let mut files = Vec::new();
    collect_font_files(dir, &mut files);
    if files.is_empty() {
        return 3;
    }

    for f in files {
        if install_machine_font(&f).is_err() {
            return 1;
        }
    }
    broadcast_font_change();
    0
}

pub fn collect_font_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_font_files(&path, out);
        } else if let Some(ext) = path.extension() {
            let ext_low = ext.to_string_lossy().to_ascii_lowercase();
            if ext_low == "ttf" || ext_low == "otf" {
                out.push(path);
            }
        }
    }
}
