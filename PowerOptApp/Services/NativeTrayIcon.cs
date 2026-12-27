using System.Runtime.InteropServices;

namespace PowerOpt.Services;

/// <summary>
/// Reines Win32 Shell_NotifyIconW Tray-Icon ohne System.Windows.Forms und ohne System.Drawing.
/// Spart ~15-20 MB RAM im Vergleich zu WinForms NotifyIcon.
/// </summary>
public sealed class NativeTrayIcon : IDisposable
{
    public const int WM_TRAYICON = 0x8001;
    private const int WM_LBUTTONUP = 0x0202;
    private const int WM_LBUTTONDBLCLK = 0x0203;
    private const int WM_RBUTTONUP = 0x0205;

    private const uint NIM_ADD = 0x00000000;
    private const uint NIM_MODIFY = 0x00000001;
    private const uint NIM_DELETE = 0x00000002;
    private const uint NIF_MESSAGE = 0x00000001;
    private const uint NIF_ICON = 0x00000002;
    private const uint NIF_TIP = 0x00000004;

    private const uint MF_STRING = 0x00000000;
    private const uint MF_CHECKED = 0x00000008;
    private const uint MF_SEPARATOR = 0x00000800;
    private const uint TPM_RETURNCMD = 0x0100;
    private const uint TPM_RIGHTBUTTON = 0x0002;

    private const int CMD_ECO = 1;
    private const int CMD_ENTERTAINMENT = 2;
    private const int CMD_BALANCED = 3;
    private const int CMD_PERF = 4;
    private const int CMD_OFF = 5;
    private const int CMD_OPEN = 6;
    private const int CMD_EXIT = 7;

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    private struct NOTIFYICONDATAW
    {
        public uint cbSize;
        public IntPtr hWnd;
        public uint uID;
        public uint uFlags;
        public uint uCallbackMessage;
        public IntPtr hIcon;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)]
        public string szTip;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct POINT { public int X; public int Y; }

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    private static extern bool Shell_NotifyIconW(uint dwMessage, ref NOTIFYICONDATAW lpData);

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    private static extern uint ExtractIconExW(string lpszFile, int nIconIndex, IntPtr[]? phiconLarge, IntPtr[]? phiconSmall, uint nIcons);

    [DllImport("user32.dll")]
    private static extern bool DestroyIcon(IntPtr hIcon);

    [DllImport("user32.dll")]
    private static extern IntPtr CreatePopupMenu();

    [DllImport("user32.dll", CharSet = CharSet.Unicode)]
    private static extern bool AppendMenuW(IntPtr hMenu, uint uFlags, UIntPtr uIDNewItem, string? lpNewItem);

    [DllImport("user32.dll")]
    private static extern int TrackPopupMenuEx(IntPtr hmenu, uint fuFlags, int x, int y, IntPtr hwnd, IntPtr lptpm);

    [DllImport("user32.dll")]
    private static extern bool DestroyMenu(IntPtr hMenu);

    [DllImport("user32.dll")]
    private static extern bool GetCursorPos(out POINT lpPoint);

    [DllImport("user32.dll")]
    private static extern bool SetForegroundWindow(IntPtr hWnd);

    private readonly IntPtr _hwnd;
    private IntPtr _hIcon;
    private bool _added;
    private PowerModeId _activeMode;

    public event Action<PowerModeId>? ModeSelected;
    public event Action? OpenRequested;
    public event Action? ExitRequested;

    public NativeTrayIcon(IntPtr hwnd, PowerModeId activeMode)
    {
        _hwnd = hwnd;
        _activeMode = activeMode;
        LoadSmallIcon();
        AddOrUpdate(NIM_ADD);
    }

    private void LoadSmallIcon()
    {
        var exePath = Environment.ProcessPath;
        if (!string.IsNullOrEmpty(exePath))
        {
            var small = new IntPtr[1];
            if (ExtractIconExW(exePath, 0, null, small, 1) > 0 && small[0] != IntPtr.Zero)
            {
                _hIcon = small[0];
            }
        }
    }

    public void UpdateMode(PowerModeId mode)
    {
        _activeMode = mode;
        if (_added) AddOrUpdate(NIM_MODIFY);
    }

    private void AddOrUpdate(uint msg)
    {
        var data = new NOTIFYICONDATAW
        {
            cbSize = (uint)Marshal.SizeOf<NOTIFYICONDATAW>(),
            hWnd = _hwnd,
            uID = 1,
            uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage = WM_TRAYICON,
            hIcon = _hIcon,
            szTip = _activeMode switch
            {
                PowerModeId.Eco => "PowerOpt · Eco",
                PowerModeId.Entertainment => "PowerOpt · Entertainment",
                PowerModeId.Balanced60 => "PowerOpt · Balanced",
                PowerModeId.Performance => "PowerOpt · Performance",
                _ => "PowerOpt · Windows Default"
            }
        };
        if (Shell_NotifyIconW(msg, ref data) && msg == NIM_ADD)
            _added = true;
    }

    public void HandleTrayMessage(IntPtr lParam)
    {
        int msg = lParam.ToInt32() & 0xFFFF;
        if (msg == WM_LBUTTONUP || msg == WM_LBUTTONDBLCLK)
        {
            OpenRequested?.Invoke();
        }
        else if (msg == WM_RBUTTONUP)
        {
            ShowContextMenu();
        }
    }

    private void ShowContextMenu()
    {
        IntPtr hMenu = CreatePopupMenu();
        if (hMenu == IntPtr.Zero) return;

        try
        {
            AppendMenuW(hMenu, MF_STRING | (_activeMode == PowerModeId.Eco ? MF_CHECKED : 0), (UIntPtr)CMD_ECO, "Eco Mode");
            AppendMenuW(hMenu, MF_STRING | (_activeMode == PowerModeId.Entertainment ? MF_CHECKED : 0), (UIntPtr)CMD_ENTERTAINMENT, "Entertainment (HDR)");
            AppendMenuW(hMenu, MF_STRING | (_activeMode == PowerModeId.Balanced60 ? MF_CHECKED : 0), (UIntPtr)CMD_BALANCED, "Balanced");
            AppendMenuW(hMenu, MF_STRING | (_activeMode == PowerModeId.Performance ? MF_CHECKED : 0), (UIntPtr)CMD_PERF, "Performance");
            AppendMenuW(hMenu, MF_STRING | (_activeMode == PowerModeId.None ? MF_CHECKED : 0), (UIntPtr)CMD_OFF, "Off (Windows Default)");
            AppendMenuW(hMenu, MF_SEPARATOR, UIntPtr.Zero, null);
            AppendMenuW(hMenu, MF_STRING, (UIntPtr)CMD_OPEN, "Open");
            AppendMenuW(hMenu, MF_STRING, (UIntPtr)CMD_EXIT, "Exit");

            GetCursorPos(out var pt);
            SetForegroundWindow(_hwnd);
            int cmd = TrackPopupMenuEx(hMenu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.X, pt.Y, _hwnd, IntPtr.Zero);

            switch (cmd)
            {
                case CMD_ECO: ModeSelected?.Invoke(PowerModeId.Eco); break;
                case CMD_ENTERTAINMENT: ModeSelected?.Invoke(PowerModeId.Entertainment); break;
                case CMD_BALANCED: ModeSelected?.Invoke(PowerModeId.Balanced60); break;
                case CMD_PERF: ModeSelected?.Invoke(PowerModeId.Performance); break;
                case CMD_OFF: ModeSelected?.Invoke(PowerModeId.None); break;
                case CMD_OPEN: OpenRequested?.Invoke(); break;
                case CMD_EXIT: ExitRequested?.Invoke(); break;
            }
        }
        finally
        {
            DestroyMenu(hMenu);
        }
    }

    public void Dispose()
    {
        if (_added)
        {
            var data = new NOTIFYICONDATAW
            {
                cbSize = (uint)Marshal.SizeOf<NOTIFYICONDATAW>(),
                hWnd = _hwnd,
                uID = 1
            };
            Shell_NotifyIconW(NIM_DELETE, ref data);
            _added = false;
        }
        if (_hIcon != IntPtr.Zero)
        {
            DestroyIcon(_hIcon);
            _hIcon = IntPtr.Zero;
        }
    }
}
