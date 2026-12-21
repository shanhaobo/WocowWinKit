using System.IO;
using System.Runtime.InteropServices;
using System.Windows.Media;
using Microsoft.Win32;

namespace WocowWinDevSettings.Interop;

/// <summary>
/// Machine-level (HKLM + C:\Windows\Fonts) TrueType/OpenType font registration helper.
/// Packaged Windows Terminal cannot see HKCU user-level fonts, so fonts must be installed machine-wide.
/// </summary>
public static class FontNative
{
    private const uint WM_FONTCHANGE = 0x001D;
    private const uint SMTO_ABORTIFHUNG = 0x0002;
    private static readonly IntPtr HWND_BROADCAST = new(0xFFFF);

    private const string FontsRegistryPath = @"SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts";

    [DllImport("gdi32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern int AddFontResourceW([MarshalAs(UnmanagedType.LPWStr)] string lpFileName);

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern IntPtr SendMessageTimeoutW(
        IntPtr hWnd,
        uint msg,
        UIntPtr wParam,
        IntPtr lParam,
        uint fuFlags,
        uint uTimeout,
        out UIntPtr lpdwResult);

    public static string GetFontDisplayName(string fontFilePath)
    {
        try
        {
            var typeface = new GlyphTypeface(new Uri(fontFilePath));
            string? family = typeface.Win32FamilyNames.Values.FirstOrDefault()
                             ?? typeface.FamilyNames.Values.FirstOrDefault();
            string? face = typeface.Win32FaceNames.Values.FirstOrDefault()
                           ?? typeface.FaceNames.Values.FirstOrDefault();

            if (!string.IsNullOrWhiteSpace(family))
            {
                if (!string.IsNullOrWhiteSpace(face)
                    && !face.Equals("Regular", StringComparison.OrdinalIgnoreCase)
                    && !family.Contains(face, StringComparison.OrdinalIgnoreCase))
                {
                    return $"{family} {face}";
                }
                return family;
            }
        }
        catch
        {
            // Fall back to filename without extension if glyph parsing fails.
        }

        return Path.GetFileNameWithoutExtension(fontFilePath);
    }

    /// <summary>
    /// Installs a font file into C:\Windows\Fonts and registers it under HKLM.
    /// </summary>
    public static (bool Installed, string RegistryName) InstallMachineFont(string sourceFontPath)
    {
        string fileName = Path.GetFileName(sourceFontPath);
        string ext = Path.GetExtension(fileName).ToLowerInvariant();
        string suffix = ext == ".otf" ? " (OpenType)" : " (TrueType)";
        string displayName = GetFontDisplayName(sourceFontPath) + suffix;

        string fontsDir = Environment.GetFolderPath(Environment.SpecialFolder.Fonts);
        string destPath = Path.Combine(fontsDir, fileName);

        if (!File.Exists(destPath) || new FileInfo(destPath).Length != new FileInfo(sourceFontPath).Length)
        {
            File.Copy(sourceFontPath, destPath, overwrite: true);
        }

        using var key = Registry.LocalMachine.OpenSubKey(FontsRegistryPath, writable: true)
                        ?? throw new UnauthorizedAccessException($"无法打开注册表键 HKLM\\{FontsRegistryPath}，请确认管理员权限。");

        key.SetValue(displayName, fileName, RegistryValueKind.String);
        AddFontResourceW(destPath);
        return (true, displayName);
    }

    public static void BroadcastFontChange()
    {
        _ = SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_FONTCHANGE,
            UIntPtr.Zero,
            IntPtr.Zero,
            SMTO_ABORTIFHUNG,
            3000,
            out _);
    }

    public static bool IsFontRegisteredInHklm(string nameFragment)
    {
        try
        {
            using var key = Registry.LocalMachine.OpenSubKey(FontsRegistryPath, writable: false);
            if (key == null) return false;

            foreach (string valueName in key.GetValueNames())
            {
                if (valueName.Contains(nameFragment, StringComparison.OrdinalIgnoreCase))
                {
                    return true;
                }

                string? val = key.GetValue(valueName)?.ToString();
                if (!string.IsNullOrWhiteSpace(val)
                    && val.Contains(nameFragment, StringComparison.OrdinalIgnoreCase))
                {
                    return true;
                }
            }
        }
        catch
        {
            return false;
        }

        return false;
    }
}
