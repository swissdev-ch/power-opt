using System.Diagnostics;
using System.Text;
using Microsoft.Win32;

namespace PowerOpt.Services;

public sealed record PowerActionResult(bool Success, string Summary, IReadOnlyList<string> Details);

public static class PowerProfileService
{
    private const string GUID_POWER_SAVER      = "a1841308-3541-4fab-bc81-f71556f20b4a";
    private const string GUID_BALANCED         = "381b4222-f694-41f0-9685-ff5bb260df2e";
    private const string GUID_HIGH_PERFORMANCE = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
    private const string GUID_ULTIMATE_PERF    = "e9a42b02-d5df-448d-aa00-03f14749eb61";

    private const string OVERLAY_POWER_EFFICIENCY = "961cc777-2547-4f9d-8174-7d86181b8a7a";
    private const string OVERLAY_BALANCED         = "00000000-0000-0000-0000-000000000000";
    private const string OVERLAY_BEST_PERFORMANCE = "ded574b5-45a0-4f42-8737-46345c09c238";

    private const string PERSONALIZE_KEY = @"SOFTWARE\Microsoft\Windows\CurrentVersion\Themes\Personalize";

    public static PowerActionResult ApplyModeConfig(ModeConfig config, string modeLabel, AppSettings settings)
    {
        var logs = new List<string>();
        bool anyError = false;

        // 1. HDR (High Dynamic Range)
        if (config.Hdr == HdrOption.Enable)
        {
            var hdrRes = HdrService.SetPrimaryHdr(true);
            logs.Add(hdrRes.Message);
        }
        else if (config.Hdr == HdrOption.Disable)
        {
            var hdrRes = HdrService.SetPrimaryHdr(false);
            logs.Add(hdrRes.Message);
        }

        // 2. Power Plan / Overlay
        if (config.PowerPlan != PowerPlanOption.Unchanged)
        {
            var schemes = GetAvailableSchemeGuids();
            switch (config.PowerPlan)
            {
                case PowerPlanOption.PowerSaver:
                    if (schemes.Contains(GUID_POWER_SAVER))
                    {
                        var (ok, outp) = RunPowerCfg($"/setactive {GUID_POWER_SAVER}");
                        logs.Add(ok ? "Power plan: Power Saver enabled." : $"Power plan error: {outp}");
                        if (!ok) anyError = true;
                    }
                    else if (schemes.Contains(GUID_BALANCED))
                    {
                        RunPowerCfg($"/setactive {GUID_BALANCED}");
                        var (ovOk, ovOut) = RunPowerCfg($"/setoverlayscheme {OVERLAY_POWER_EFFICIENCY}");
                        logs.Add(ovOk ? "Power mode: Best Power Efficiency." : $"Overlay note: {ovOut}");
                    }
                    break;

                case PowerPlanOption.Balanced:
                    if (schemes.Contains(GUID_BALANCED))
                    {
                        var (ok, outp) = RunPowerCfg($"/setactive {GUID_BALANCED}");
                        RunPowerCfg($"/setoverlayscheme {OVERLAY_BALANCED}");
                        logs.Add(ok ? "Power mode: Balanced." : $"Power plan error: {outp}");
                        if (!ok) anyError = true;
                    }
                    break;

                case PowerPlanOption.BestPerformance:
                    if (schemes.Contains(GUID_HIGH_PERFORMANCE))
                    {
                        var (ok, outp) = RunPowerCfg($"/setactive {GUID_HIGH_PERFORMANCE}");
                        logs.Add(ok ? "Power plan: High Performance enabled." : $"Power plan error: {outp}");
                        if (!ok) anyError = true;
                    }
                    else if (schemes.Contains(GUID_ULTIMATE_PERF))
                    {
                        var (ok, outp) = RunPowerCfg($"/setactive {GUID_ULTIMATE_PERF}");
                        logs.Add(ok ? "Power plan: Ultimate Performance enabled." : $"Power plan error: {outp}");
                        if (!ok) anyError = true;
                    }
                    else if (schemes.Contains(GUID_BALANCED))
                    {
                        RunPowerCfg($"/setactive {GUID_BALANCED}");
                        var (ovOk, ovOut) = RunPowerCfg($"/setoverlayscheme {OVERLAY_BEST_PERFORMANCE}");
                        logs.Add(ovOk ? "Power mode: Best Performance." : $"Overlay note: {ovOut}");
                    }
                    break;
            }
        }

        // 3. CPU Turbo Boost
        if (config.CpuBoost == CpuBoostOption.Disable)
            logs.Add(SetCpuBoostMode(disable: true));
        else if (config.CpuBoost == CpuBoostOption.Enable)
            logs.Add(SetCpuBoostMode(disable: false));

        // 4. Max CPU Processor State (%)
        if (config.MaxCpuStatePercent is >= 30 and <= 100)
            logs.Add(SetMaxCpuState(config.MaxCpuStatePercent));

        // 5. Windows Transparency
        if (config.Transparency == TransparencyOption.Disable)
            logs.Add(SetTransparencyForEco(settings));
        else if (config.Transparency == TransparencyOption.Restore)
        {
            var restoreLog = RestoreTransparency(settings);
            if (restoreLog != null) logs.Add(restoreLog);
        }

        // 6. Optional Display Brightness (only touched if user explicitly chose a %)
        if (config.BrightnessPercent is >= 0 and <= 100)
            logs.Add(SetDisplayBrightness(config.BrightnessPercent));

        // 7. Windows Battery Saver
        switch (config.BatterySaver)
        {
            case BatterySaverOption.EnableAlways:
                logs.Add(SetWindowsBatterySaver(enable: true, thresholdPercent: 100));
                break;
            case BatterySaverOption.Default20:
                logs.Add(SetWindowsBatterySaver(enable: false, thresholdPercent: 20));
                break;
            case BatterySaverOption.DisableAlways:
                logs.Add(SetWindowsBatterySaver(enable: false, thresholdPercent: 0));
                break;
        }

        return new PowerActionResult(!anyError, anyError ? $"{modeLabel} active (with notes)." : $"{modeLabel} active.", logs);
    }

    public static PowerActionResult ResetToWindowsDefault(AppSettings settings)
    {
        var logs = new List<string>();
        var schemes = GetAvailableSchemeGuids();

        if (schemes.Contains(GUID_BALANCED))
        {
            RunPowerCfg($"/setactive {GUID_BALANCED}");
            RunPowerCfg($"/setoverlayscheme {OVERLAY_BALANCED}");
            logs.Add("powercfg: Restored Windows default (Balanced).");
        }

        logs.Add(SetCpuBoostMode(disable: false));
        logs.Add(SetMaxCpuState(100));
        var transLog = RestoreTransparency(settings);
        if (transLog != null) logs.Add(transLog);

        logs.Add(SetWindowsBatterySaver(enable: false, thresholdPercent: 20));
        return new PowerActionResult(true, "Windows Default active.", logs);
    }

    private static string SetCpuBoostMode(bool disable)
    {
        int val = disable ? 0 : 2;
        var (okDc, outDc) = RunPowerCfg($"/setdcvalueindex SCHEME_CURRENT SUB_PROCESSOR PERFBOOSTMODE {val}");
        var (okAc, _) = RunPowerCfg($"/setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PERFBOOSTMODE {val}");
        RunPowerCfg("/setactive SCHEME_CURRENT");

        if (okDc || okAc)
            return disable ? "CPU Turbo Boost: Disabled." : "CPU Turbo Boost: Enabled (default).";
        return $"CPU Turbo Boost note: {outDc}";
    }

    private static string SetMaxCpuState(int percent)
    {
        var (okDc, outDc) = RunPowerCfg($"/setdcvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMAX {percent}");
        var (okAc, _) = RunPowerCfg($"/setacvalueindex SCHEME_CURRENT SUB_PROCESSOR PROCTHROTTLEMAX {percent}");
        RunPowerCfg("/setactive SCHEME_CURRENT");

        if (okDc || okAc)
            return $"Max CPU State: {percent}%.";
        return $"Max CPU State note: {outDc}";
    }

    private static string SetDisplayBrightness(int percent)
    {
        try
        {
            using var proc = new Process();
            proc.StartInfo = new ProcessStartInfo
            {
                FileName = "powershell.exe",
                Arguments = $"-NoProfile -Command \"(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightnessMethods | Select-Object -First 1) | Invoke-CimMethod -MethodName WmiSetBrightness -Arguments @{{Timeout=1;Brightness={percent}}} | Out-Null\"",
                UseShellExecute = false,
                RedirectStandardError = true,
                CreateNoWindow = true
            };
            proc.Start();
            proc.WaitForExit(3000);
            return proc.ExitCode == 0
                ? $"Display Brightness: {percent}%."
                : "Display Brightness: Not supported on this display (external/desktop monitor).";
        }
        catch (Exception ex)
        {
            return $"Display Brightness error: {ex.Message}";
        }
    }

    private static string SetTransparencyForEco(AppSettings settings)
    {
        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(PERSONALIZE_KEY, writable: true);
            if (key == null) return "Transparency: Registry key not found.";

            if (settings.SavedTransparencyValue == null)
            {
                var current = key.GetValue("EnableTransparency");
                settings.SavedTransparencyValue = current is int iv ? iv : 1;
            }

            key.SetValue("EnableTransparency", 0, RegistryValueKind.DWord);
            return "Windows Transparency: Disabled.";
        }
        catch (Exception ex)
        {
            return $"Transparency error: {ex.Message}";
        }
    }

    private static string? RestoreTransparency(AppSettings settings)
    {
        if (settings.SavedTransparencyValue == null) return null;

        try
        {
            using var key = Registry.CurrentUser.OpenSubKey(PERSONALIZE_KEY, writable: true);
            if (key != null)
            {
                int restoreVal = settings.SavedTransparencyValue.Value;
                key.SetValue("EnableTransparency", restoreVal, RegistryValueKind.DWord);
                settings.SavedTransparencyValue = null;
                return restoreVal == 1
                    ? "Windows Transparency: Restored (On)."
                    : "Windows Transparency: Kept original state (Off).";
            }
        }
        catch (Exception ex)
        {
            return $"Transparency restore failed: {ex.Message}";
        }
        return null;
    }

    private static string SetWindowsBatterySaver(bool enable, int thresholdPercent)
    {
        var (ok1, out1) = RunPowerCfg($"/setdcvalueindex SCHEME_CURRENT SUB_ENERGYSAVER ESBATTTHRESHOLD {thresholdPercent}");
        var (ok2, out2) = RunPowerCfg("/setactive SCHEME_CURRENT");

        if (ok1 && ok2)
        {
            if (enable) return "Battery Saver: Enabled (100% threshold on battery).";
            return thresholdPercent == 0
                ? "Battery Saver: Disabled (0% threshold)."
                : $"Battery Saver: Windows default ({thresholdPercent}%).";
        }

        if (enable)
        {
            try
            {
                Process.Start(new ProcessStartInfo("ms-settings:powersleep") { UseShellExecute = true });
                return "Battery Saver API blocked -> opened Windows Power settings.";
            }
            catch (Exception ex)
            {
                return $"Battery Saver error: {ex.Message}";
            }
        }

        return $"Battery Saver note: {out1} {out2}".Trim();
    }

    private static HashSet<string> GetAvailableSchemeGuids()
    {
        var set = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        var (ok, output) = RunPowerCfg("/list");
        if (!ok || string.IsNullOrWhiteSpace(output)) return set;

        foreach (var line in output.Split('\n'))
        {
            var idx = line.IndexOf(':');
            if (idx < 0) continue;
            var rest = line[(idx + 1)..].Trim();
            var firstToken = rest.Split(' ', StringSplitOptions.RemoveEmptyEntries).FirstOrDefault();
            if (firstToken is { Length: 36 } && Guid.TryParse(firstToken, out _))
                set.Add(firstToken);
        }
        return set;
    }

    private static (bool Success, string Output) RunPowerCfg(string arguments)
    {
        try
        {
            using var proc = new Process();
            proc.StartInfo = new ProcessStartInfo
            {
                FileName = "powercfg.exe",
                Arguments = arguments,
                UseShellExecute = false,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                CreateNoWindow = true,
                StandardOutputEncoding = Encoding.UTF8,
                StandardErrorEncoding = Encoding.UTF8
            };
            proc.Start();
            string stdout = proc.StandardOutput.ReadToEnd();
            string stderr = proc.StandardError.ReadToEnd();
            proc.WaitForExit(4000);

            string combined = string.IsNullOrWhiteSpace(stderr) ? stdout.Trim() : $"{stdout.Trim()} {stderr.Trim()}".Trim();
            return (proc.ExitCode == 0, combined);
        }
        catch (Exception ex)
        {
            return (false, ex.Message);
        }
    }
}
