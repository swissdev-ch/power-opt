using System.Diagnostics;
using System.Runtime.InteropServices;

namespace PowerOpt.Services;

public readonly record struct SystemPowerInfo(bool IsAcOnline, int BatteryPercent);

public static class NativeSystem
{
    public const int WM_POWERBROADCAST = 0x0218;
    public const int PBT_APMPOWERSTATUSCHANGE = 0x000A;

    [StructLayout(LayoutKind.Sequential)]
    private struct SYSTEM_POWER_STATUS
    {
        public byte ACLineStatus;        // 0 = Offline (DC), 1 = Online (AC), 255 = Unknown
        public byte BatteryFlag;
        public byte BatteryLifePercent;  // 0..100, 255 = Unknown
        public byte SystemStatusFlag;
        public int BatteryLifeTime;
        public int BatteryFullLifeTime;
    }

    [DllImport("kernel32.dll")]
    private static extern bool GetSystemPowerStatus(out SYSTEM_POWER_STATUS lpSystemPowerStatus);

    [DllImport("kernel32.dll")]
    private static extern bool K32EmptyWorkingSet(IntPtr hProcess);

    public static SystemPowerInfo GetPowerInfo()
    {
        if (GetSystemPowerStatus(out var s))
        {
            bool isAc = s.ACLineStatus == 1;
            int pct = s.BatteryLifePercent <= 100 ? s.BatteryLifePercent : -1;
            return new SystemPowerInfo(isAc, pct);
        }
        return new SystemPowerInfo(true, -1);
    }

    /// <summary>
    /// Gibt ungenutzten RAM sofort ans Betriebssystem zurueck (minimaler Working Set).
    /// </summary>
    public static void TrimMemory()
    {
        try
        {
            GC.Collect(GC.MaxGeneration, GCCollectionMode.Optimized, blocking: false);
            using var proc = Process.GetCurrentProcess();
            K32EmptyWorkingSet(proc.Handle);
        }
        catch
        {
            // Ignorieren
        }
    }
}
