using System.Runtime.InteropServices;

namespace PowerOpt.Services;

public sealed record HdrStatus(bool Supported, bool Enabled);

public sealed record HdrChangeResult(bool Success, string Message);

/// <summary>
/// Controls Windows HDR (Advanced Color) on the primary display via native Win32 DisplayConfig API.
/// Gracefully reports unsupported on SDR-only displays.
/// </summary>
public static class HdrService
{
    private const uint QDC_ONLY_ACTIVE_PATHS = 0x00000002;
    private const uint DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO = 9;
    private const uint DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE = 10;

    [StructLayout(LayoutKind.Sequential)]
    private struct LUID
    {
        public uint LowPart;
        public int HighPart;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_RATIONAL
    {
        public uint Numerator;
        public uint Denominator;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_PATH_SOURCE_INFO
    {
        public LUID adapterId;
        public uint id;
        public uint modeInfoIdx;
        public uint statusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_PATH_TARGET_INFO
    {
        public LUID adapterId;
        public uint id;
        public uint modeInfoIdx;
        public uint outputTechnology;
        public uint rotation;
        public uint scaling;
        public DISPLAYCONFIG_RATIONAL refreshRate;
        public uint scanLineOrdering;
        [MarshalAs(UnmanagedType.Bool)]
        public bool targetAvailable;
        public uint statusFlags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_PATH_INFO
    {
        public DISPLAYCONFIG_PATH_SOURCE_INFO sourceInfo;
        public DISPLAYCONFIG_PATH_TARGET_INFO targetInfo;
        public uint flags;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_MODE_INFO
    {
        public uint infoType;
        public uint id;
        public LUID adapterId;
        [MarshalAs(UnmanagedType.ByValArray, SizeConst = 48)]
        public byte[] modeInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_DEVICE_INFO_HEADER
    {
        public uint type;
        public uint size;
        public LUID adapterId;
        public uint id;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO
    {
        public DISPLAYCONFIG_DEVICE_INFO_HEADER header;
        public uint value; // bit 0 = supported, bit 1 = enabled, bit 2 = wideColorEnforced, bit 3 = forceDisabled
        public uint colorEncoding;
        public uint bitsPerColorChannel;
    }

    [StructLayout(LayoutKind.Sequential)]
    private struct DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE
    {
        public DISPLAYCONFIG_DEVICE_INFO_HEADER header;
        public uint value; // bit 0 = enableAdvancedColor
    }

    [DllImport("user32.dll")]
    private static extern int GetDisplayConfigBufferSizes(uint flags, out uint numPathArrayElements, out uint numModeInfoArrayElements);

    [DllImport("user32.dll")]
    private static extern int QueryDisplayConfig(
        uint flags,
        ref uint numPathArrayElements,
        [Out] DISPLAYCONFIG_PATH_INFO[] pathArray,
        ref uint numModeInfoArrayElements,
        [Out] DISPLAYCONFIG_MODE_INFO[] modeInfoArray,
        IntPtr currentTopologyId);

    [DllImport("user32.dll")]
    private static extern int DisplayConfigGetDeviceInfo(ref DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO requestPacket);

    [DllImport("user32.dll")]
    private static extern int DisplayConfigSetDeviceInfo(ref DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE setPacket);

    public static HdrStatus GetPrimaryHdrStatus()
    {
        var target = GetPrimaryTarget();
        if (target == null) return new HdrStatus(false, false);

        var info = new DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO
        {
            header = new DISPLAYCONFIG_DEVICE_INFO_HEADER
            {
                type = DISPLAYCONFIG_DEVICE_INFO_GET_ADVANCED_COLOR_INFO,
                size = (uint)Marshal.SizeOf<DISPLAYCONFIG_GET_ADVANCED_COLOR_INFO>(),
                adapterId = target.Value.adapterId,
                id = target.Value.targetId
            }
        };

        if (DisplayConfigGetDeviceInfo(ref info) != 0)
            return new HdrStatus(false, false);

        bool supported = (info.value & 0x1) != 0;
        bool enabled = (info.value & 0x2) != 0;
        return new HdrStatus(supported, enabled);
    }

    public static HdrChangeResult SetPrimaryHdr(bool enable)
    {
        var target = GetPrimaryTarget();
        if (target == null)
            return new HdrChangeResult(false, "HDR: No active display path found.");

        var status = GetPrimaryHdrStatus();
        if (!status.Supported)
            return new HdrChangeResult(false, "HDR: Not supported on this display.");

        if (status.Enabled == enable)
            return new HdrChangeResult(true, enable ? "HDR: Already enabled." : "HDR: Already disabled.");

        var setReq = new DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE
        {
            header = new DISPLAYCONFIG_DEVICE_INFO_HEADER
            {
                type = DISPLAYCONFIG_DEVICE_INFO_SET_ADVANCED_COLOR_STATE,
                size = (uint)Marshal.SizeOf<DISPLAYCONFIG_SET_ADVANCED_COLOR_STATE>(),
                adapterId = target.Value.adapterId,
                id = target.Value.targetId
            },
            value = enable ? 1u : 0u
        };

        int rc = DisplayConfigSetDeviceInfo(ref setReq);
        if (rc == 0)
            return new HdrChangeResult(true, enable ? "HDR: Enabled." : "HDR: Disabled.");

        return new HdrChangeResult(false, $"HDR: Switch failed (Win32 error {rc}).");
    }

    private static (LUID adapterId, uint targetId)? GetPrimaryTarget()
    {
        if (GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, out uint pathCount, out uint modeCount) != 0 || pathCount == 0)
            return null;

        var paths = new DISPLAYCONFIG_PATH_INFO[pathCount];
        var modes = new DISPLAYCONFIG_MODE_INFO[modeCount];
        if (QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, ref pathCount, paths, ref modeCount, modes, IntPtr.Zero) != 0)
            return null;

        // Prefer first available active target (primary display)
        for (int i = 0; i < pathCount; i++)
        {
            if (paths[i].targetInfo.targetAvailable)
            {
                return (paths[i].targetInfo.adapterId, paths[i].targetInfo.id);
            }
        }
        return null;
    }
}
