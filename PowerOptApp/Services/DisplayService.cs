using System.Runtime.InteropServices;

namespace PowerOpt.Services;

public sealed record DisplayModeInfo(int Width, int Height, int RefreshRateHz, IReadOnlyList<int> SupportedRates);

public sealed record DisplayChangeResult(bool Success, string Message);

public static class DisplayService
{
    private const int ENUM_CURRENT_SETTINGS = -1;
    private const int DM_DISPLAYFREQUENCY = 0x00400000;
    private const int CDS_UPDATEREGISTRY = 0x00000001;
    private const int CDS_TEST = 0x00000002;
    private const int DISP_CHANGE_SUCCESSFUL = 0;
    private const int DISP_CHANGE_RESTART = 1;
    private const int DISP_CHANGE_BADMODE = -2;

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct DEVMODEW
    {
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string dmDeviceName;
        public short dmSpecVersion;
        public short dmDriverVersion;
        public short dmSize;
        public short dmDriverExtra;
        public int dmFields;
        public int dmPositionX;
        public int dmPositionY;
        public int dmDisplayOrientation;
        public int dmDisplayFixedOutput;
        public short dmColor;
        public short dmDuplex;
        public short dmYResolution;
        public short dmTTOption;
        public short dmCollate;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)]
        public string dmFormName;
        public short dmLogPixels;
        public int dmBitsPerPel;
        public int dmPelsWidth;
        public int dmPelsHeight;
        public int dmDisplayFlags;
        public int dmDisplayFrequency;
        public int dmICMMethod;
        public int dmICMIntent;
        public int dmMediaType;
        public int dmDitherType;
        public int dmReserved1;
        public int dmReserved2;
        public int dmPanningWidth;
        public int dmPanningHeight;
    }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern bool EnumDisplaySettingsExW(string? lpszDeviceName, int iModeNum, ref DEVMODEW lpDevMode, int dwFlags);

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern int ChangeDisplaySettingsExW(string? lpszDeviceName, ref DEVMODEW lpDevMode, IntPtr hwnd, int dwFlags, IntPtr lParam);

    public static DisplayModeInfo GetCurrentMode()
    {
        var current = CreateDevMode();
        if (!EnumDisplaySettingsExW(null, ENUM_CURRENT_SETTINGS, ref current, 0))
            return new DisplayModeInfo(0, 0, 0, Array.Empty<int>());

        var rates = new SortedSet<int>();
        var probe = CreateDevMode();
        for (int i = 0; EnumDisplaySettingsExW(null, i, ref probe, 0); i++)
        {
            if (probe.dmPelsWidth == current.dmPelsWidth &&
                probe.dmPelsHeight == current.dmPelsHeight &&
                probe.dmBitsPerPel == current.dmBitsPerPel &&
                probe.dmDisplayFrequency > 0)
            {
                rates.Add(probe.dmDisplayFrequency);
            }
            probe = CreateDevMode();
        }

        return new DisplayModeInfo(current.dmPelsWidth, current.dmPelsHeight, current.dmDisplayFrequency, rates.ToList());
    }

    /// <summary>
    /// Changes only the refresh rate via ChangeDisplaySettingsEx without altering current resolution.
    /// </summary>
    public static DisplayChangeResult SetRefreshRate(int targetHz)
    {
        var current = CreateDevMode();
        if (!EnumDisplaySettingsExW(null, ENUM_CURRENT_SETTINGS, ref current, 0))
            return new DisplayChangeResult(false, "Unable to read current display mode.");

        if (current.dmDisplayFrequency == targetHz)
            return new DisplayChangeResult(true, $"Display already running at {current.dmPelsWidth}x{current.dmPelsHeight} @ {targetHz} Hz.");

        var info = GetCurrentMode();
        if (info.SupportedRates.Count > 0 && !info.SupportedRates.Contains(targetHz))
        {
            var available = string.Join(", ", info.SupportedRates.Select(r => $"{r} Hz"));
            return new DisplayChangeResult(false, $"{targetHz} Hz is not supported at {current.dmPelsWidth}x{current.dmPelsHeight} (available: {available}).");
        }

        current.dmFields = DM_DISPLAYFREQUENCY;
        current.dmDisplayFrequency = targetHz;

        int testResult = ChangeDisplaySettingsExW(null, ref current, IntPtr.Zero, CDS_TEST, IntPtr.Zero);
        if (testResult != DISP_CHANGE_SUCCESSFUL)
        {
            string reason = testResult == DISP_CHANGE_BADMODE ? "unsupported mode" : "driver rejected";
            return new DisplayChangeResult(false, $"Display mode test for {targetHz} Hz failed (Win32 code {testResult}: {reason}).");
        }

        int applyResult = ChangeDisplaySettingsExW(null, ref current, IntPtr.Zero, CDS_UPDATEREGISTRY, IntPtr.Zero);
        if (applyResult == DISP_CHANGE_SUCCESSFUL)
            return new DisplayChangeResult(true, $"Display set to {current.dmPelsWidth}x{current.dmPelsHeight} @ {targetHz} Hz.");

        if (applyResult == DISP_CHANGE_RESTART)
            return new DisplayChangeResult(true, $"{targetHz} Hz applied (restart required by driver).");

        return new DisplayChangeResult(false, $"ChangeDisplaySettingsEx failed (Win32 code {applyResult}).");
    }

    private static DEVMODEW CreateDevMode() => new() { dmSize = (short)Marshal.SizeOf<DEVMODEW>() };
}
