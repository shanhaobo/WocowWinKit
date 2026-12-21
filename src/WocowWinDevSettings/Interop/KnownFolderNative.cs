using System.Runtime.InteropServices;

namespace WocowWinDevSettings.Interop;

/// <summary>
/// Win32 Known Folders P/Invoke wrapper (shell32.dll).
/// </summary>
public static class KnownFolderNative
{
    public const uint KF_FLAG_DEFAULT = 0x00000000;
    public const uint KF_FLAG_DONT_VERIFY = 0x00004000;

    private const uint SHCNE_UPDATEDIR = 0x00001000;
    private const uint SHCNE_ASSOCCHANGED = 0x08000000;
    private const uint SHCNF_IDLIST = 0x0000;
    private const uint SHCNF_PATHW = 0x0005;

    public static readonly Guid Desktop = new("B4BFCC3A-DB2C-424C-B029-7FE99A87C641");
    public static readonly Guid Documents = new("FDD39AD0-238F-46AF-ADB4-6C85480369C7");
    public static readonly Guid Downloads = new("374DE290-123F-4565-9164-39C4925E467B");
    public static readonly Guid Pictures = new("33E28130-4E1E-4676-835A-98395C3BC3BB");
    public static readonly Guid Music = new("4BD8D571-6D19-48D3-BE97-422220080E43");
    public static readonly Guid Videos = new("18989B1D-99B5-455B-841C-AB7C74E4DDFC");
    public static readonly Guid Favorites = new("1777F761-68AD-4D8A-87BD-30B759FA33DD");
    public static readonly Guid Links = new("BFB9D5E0-C6A9-404C-B2B2-AE6DB6AF4968");
    public static readonly Guid SavedGames = new("4C5C32FF-BB9D-43B0-B5B4-2D72E54EAAA4");
    public static readonly Guid Contacts = new("56784854-C6CB-462B-8169-88E350ACB882");
    public static readonly Guid Searches = new("7D1D3A04-DEBB-4115-95CF-2F29DA2920DA");
    public static readonly Guid Objects3D = new("31C0DD25-9439-4F12-BF41-7FF4C38EA822");

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    private static extern int SHGetKnownFolderPath(
        [In] ref Guid rfid,
        uint dwFlags,
        IntPtr hToken,
        out IntPtr ppszPath);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode, ExactSpelling = true)]
    private static extern int SHSetKnownFolderPath(
        [In] ref Guid rfid,
        uint dwFlags,
        IntPtr hToken,
        [MarshalAs(UnmanagedType.LPWStr)] string pszPath);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    private static extern void SHChangeNotify(
        uint wEventId,
        uint uFlags,
        IntPtr dwItem1,
        IntPtr dwItem2);

    public static string? GetPath(Guid folderId)
    {
        var id = folderId;
        int hr = SHGetKnownFolderPath(ref id, KF_FLAG_DONT_VERIFY, IntPtr.Zero, out IntPtr ptr);
        if (hr != 0 || ptr == IntPtr.Zero)
        {
            return null;
        }

        try
        {
            return Marshal.PtrToStringUni(ptr);
        }
        finally
        {
            Marshal.FreeCoTaskMem(ptr);
        }
    }

    public static void SetPath(Guid folderId, string newPath)
    {
        var id = folderId;
        int hr = SHSetKnownFolderPath(ref id, KF_FLAG_DEFAULT, IntPtr.Zero, newPath);
        if (hr != 0)
        {
            Marshal.ThrowExceptionForHR(hr);
        }
    }

    public static void NotifyShellChanged(string? changedDir = null)
    {
        if (!string.IsNullOrWhiteSpace(changedDir))
        {
            IntPtr pathPtr = Marshal.StringToHGlobalUni(changedDir);
            try
            {
                SHChangeNotify(SHCNE_UPDATEDIR, SHCNF_PATHW, pathPtr, IntPtr.Zero);
            }
            finally
            {
                Marshal.FreeHGlobal(pathPtr);
            }
        }

        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, IntPtr.Zero, IntPtr.Zero);
    }
}
