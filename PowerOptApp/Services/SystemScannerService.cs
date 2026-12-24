using System.Diagnostics;
using System.IO;
using System.Text;
using System.Text.Json;
using System.Text.RegularExpressions;
using Microsoft.Win32;

namespace PowerOpt.Services;

public sealed class ScanItem
{
    public bool Selected { get; set; }
    public string Type { get; init; } = "Service";
    public string Name { get; init; } = "";
    public string DisplayName { get; init; } = "";
    public string Category { get; init; } = "";
    public string CurrentState { get; init; } = "";
    public string StartMode { get; init; } = "";
    public string PathOrLocation { get; init; } = "";
    public string Command { get; init; } = "";
    public string Risk { get; init; } = "";
    public bool IsAlreadyBlocked =>
        (Type == "Service" && string.Equals(StartMode, "Disabled", StringComparison.OrdinalIgnoreCase)) ||
        CurrentState.StartsWith("Blocked", StringComparison.OrdinalIgnoreCase);
}

public static class SystemScannerService
{
    // HARD SAFETY GUARD: Microsoft Defender / Windows Security must NEVER be touched
    private static readonly HashSet<string> ProtectedNames = new(StringComparer.OrdinalIgnoreCase)
    {
        "WinDefend", "WdNisSvc", "WdNisDrv", "WdFilter", "WdBoot",
        "MDCoreSvc", "SecurityHealthService", "Sense", "mpssvc", "wscsvc",
        "SecurityHealth"
    };

    private static readonly (string Pattern, string Category, string Risk)[] ServiceRules =
    {
        (@"^(McAfee|McShield|McTaskManager|mfe|WebAdvisor|Norton|Avast|AVG|Kaspersky)", "3rd-Party AV/Bloat", "3rd-party AV/bloatware (Windows Defender remains active)"),
        (@"^HP Comm Recover$", "OEM / HP", "HP Support Assistant communication recovery"),
        (@"^HPAppHelperCap$", "OEM / HP", "myHP / HP background app integration"),
        (@"^HPDiagsCap$", "OEM / HP", "Automatic HP hardware diagnostics/telemetry"),
        (@"^HPNetworkCap$", "OEM / HP", "HP network telemetry / booster helper"),
        (@"^HPSysInfoCap$", "OEM / HP", "HP system info collection for myHP/Support Assistant"),
        (@"^HPDCService$", "OEM / HP", "HP Display Control color presets (Windows & PowerOpt stay active)"),
        (@"^(HPTouchpoint|HPOmen|HPSupport|HP.*Analytics|HP.*Telemetry)", "OEM / HP", "HP telemetry / support background service"),
        (@"^DiagTrack$", "MS Telemetry", "Windows diagnostic telemetry (no daily impact)"),
        (@"^dmwappushservice$", "MS Telemetry", "WAP push routing for telemetry/MDM"),
        (@"^MapsBroker$", "MS Service", "Offline Windows Maps background updates"),
        (@"^RetailDemo$", "MS Service", "None (store demo devices only)"),
        (@"^WerSvc$", "MS Telemetry", "Automatic crash report upload to Microsoft"),
        (@"^XblAuthManager$", "MS Xbox", "Xbox Live sign-in / Xbox App / Game Pass"),
        (@"^XblGameSave$", "MS Xbox", "Xbox cloud save synchronization"),
        (@"^XboxGipSvc$", "MS Xbox", "Extended Xbox accessory management"),
        (@"^XboxNetApiSvc$", "MS Xbox", "Xbox Live multiplayer networking"),
        (@"^edgeupdatem?$", "MS Updater", "Edge background auto-update (manual update still works)"),
        (@"^GoogleUpdater.*Service", "Updater/Bloat", "Google background auto-update (manual update still works)"),
        (@"^IntelTelemetryAgent$", "Telemetry/Bloat", "Intel telemetry (no functional impact)"),
        (@"^Intel Analytics Service$", "Telemetry/Bloat", "Intel analytics telemetry (no functional impact)"),
        (@"^SystemUsageReportSvc", "Telemetry/Bloat", "Intel usage report telemetry (no functional impact)"),
        (@"^DSAUpdateService$", "Updater/Bloat", "Intel Driver & Support Assistant background updater")
    };

    private static readonly (string Pattern, string Category, string Risk)[] AutostartRules =
    {
        (@"McAfee|WebAdvisor|Norton|Avast|AVG", "3rd-Party AV/Bloat", "3rd-party AV/bloatware at login"),
        (@"DisplayControl\.exe", "OEM / HP", "HP Display Control tray/color switcher"),
        (@"HPSEU_Host_Launcher", "OEM / HP", "HP System Event Utility OSD overlays (standard hotkeys stay active)"),
        (@"HP.*(Support|Assistant|Touchpoint|Telemetry)", "OEM / HP", "HP helper utility at login"),
        (@"GoogleUpdaterTask", "Updater/Bloat", "Google user updater at login")
    };

    public static string GetBackupDirectory()
    {
        var dir = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "PowerOptimisation",
            "Backups");
        Directory.CreateDirectory(dir);
        return dir;
    }

    public static async Task<List<ScanItem>> ScanSystemAsync()
    {
        return await Task.Run(() =>
        {
            var items = new List<ScanItem>();

            var svcJson = RunPowerShellOutput(
                "Get-CimInstance Win32_Service | Select-Object Name,DisplayName,State,StartMode,PathName | ConvertTo-Json -Compress");

            if (!string.IsNullOrWhiteSpace(svcJson))
            {
                using var doc = JsonDocument.Parse(svcJson);
                var elements = doc.RootElement.ValueKind == JsonValueKind.Array
                    ? doc.RootElement.EnumerateArray().ToList()
                    : new List<JsonElement> { doc.RootElement };

                foreach (var el in elements)
                {
                    string name = el.TryGetProperty("Name", out var pName) ? pName.GetString() ?? "" : "";
                    if (string.IsNullOrWhiteSpace(name) || ProtectedNames.Contains(name))
                        continue;

                    foreach (var (pattern, cat, risk) in ServiceRules)
                    {
                        if (Regex.IsMatch(name, pattern, RegexOptions.IgnoreCase))
                        {
                            string display = el.TryGetProperty("DisplayName", out var pDisp) ? pDisp.GetString() ?? name : name;
                            string state = el.TryGetProperty("State", out var pState) ? pState.GetString() ?? "" : "";
                            string startMode = el.TryGetProperty("StartMode", out var pMode) ? pMode.GetString() ?? "" : "";
                            string pathName = el.TryGetProperty("PathName", out var pPath) ? pPath.GetString() ?? "" : "";

                            bool alreadyDisabled = string.Equals(startMode, "Disabled", StringComparison.OrdinalIgnoreCase);
                            items.Add(new ScanItem
                            {
                                Selected = !alreadyDisabled,
                                Type = "Service",
                                Name = name,
                                DisplayName = display,
                                Category = cat,
                                CurrentState = $"{startMode} / {state}",
                                StartMode = startMode,
                                PathOrLocation = pathName,
                                Risk = risk
                            });
                            break;
                        }
                    }
                }
            }

            ScanRegistryRun(Registry.LocalMachine, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", @"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", items);
            ScanRegistryRun(Registry.LocalMachine, @"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", @"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", items);
            ScanRegistryRun(Registry.CurrentUser, @"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", @"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", items);

            return items.OrderBy(i => i.IsAlreadyBlocked).ThenBy(i => i.Category).ThenBy(i => i.Name).ToList();
        });
    }

    private static void ScanRegistryRun(RegistryKey root, string subKey, string psPath, List<ScanItem> items)
    {
        try
        {
            using var key = root.OpenSubKey(subKey, false);
            if (key == null) return;

            foreach (var valueName in key.GetValueNames())
            {
                if (ProtectedNames.Contains(valueName)) continue;
                var cmd = key.GetValue(valueName)?.ToString() ?? "";

                foreach (var (pattern, cat, risk) in AutostartRules)
                {
                    if (Regex.IsMatch(valueName, pattern, RegexOptions.IgnoreCase) ||
                        Regex.IsMatch(cmd, pattern, RegexOptions.IgnoreCase))
                    {
                        items.Add(new ScanItem
                        {
                            Selected = true,
                            Type = "Startup",
                            Name = valueName,
                            DisplayName = valueName,
                            Category = cat,
                            CurrentState = $"Active ({(root == Registry.CurrentUser ? "HKCU" : "HKLM")})",
                            StartMode = "Run",
                            PathOrLocation = psPath,
                            Command = cmd,
                            Risk = risk
                        });
                        break;
                    }
                }
            }
        }
        catch { }
    }

    public static async Task<(bool Success, string Message)> BlockSelectedWithBackupAsync(IReadOnlyList<ScanItem> selectedItems)
    {
        var safeItems = selectedItems.Where(i => !ProtectedNames.Contains(i.Name)).ToList();
        if (safeItems.Count == 0)
            return (false, "No blockable items selected.");

        string backupDir = GetBackupDirectory();
        string stamp = DateTime.Now.ToString("yyyyMMdd-HHmmss");

        var services = safeItems.Where(i => i.Type == "Service").ToList();
        var autostarts = safeItems.Where(i => i.Type == "Startup").ToList();

        var jsonOpts = new JsonSerializerOptions { WriteIndented = true };
        if (services.Count > 0)
        {
            var svcBackupObj = services.Select(s => new
            {
                s.Name,
                s.DisplayName,
                s.Category,
                State = s.CurrentState.Contains("Running", StringComparison.OrdinalIgnoreCase) ? "Running" : "Stopped",
                s.StartMode,
                PathName = s.PathOrLocation,
                s.Risk
            }).ToList();

            string svcJson = JsonSerializer.Serialize(svcBackupObj, jsonOpts);
            await File.WriteAllTextAsync(Path.Combine(backupDir, $"services-backup-{stamp}.json"), svcJson, Encoding.UTF8);

            string mainSvcBackup = Path.Combine(backupDir, "services-backup.json");
            if (!File.Exists(mainSvcBackup))
                await File.WriteAllTextAsync(mainSvcBackup, svcJson, Encoding.UTF8);
        }

        if (autostarts.Count > 0)
        {
            var autoBackupObj = autostarts.Select(a => new
            {
                Location = a.PathOrLocation,
                a.Name,
                a.Command,
                a.Category,
                a.Risk
            }).ToList();

            string autoJson = JsonSerializer.Serialize(autoBackupObj, jsonOpts);
            await File.WriteAllTextAsync(Path.Combine(backupDir, $"autostarts-backup-{stamp}.json"), autoJson, Encoding.UTF8);

            string mainAutoBackup = Path.Combine(backupDir, "autostarts-backup.json");
            if (!File.Exists(mainAutoBackup))
                await File.WriteAllTextAsync(mainAutoBackup, autoJson, Encoding.UTF8);
        }

        EnsureRollbackScript(backupDir);

        string tempScript = Path.Combine(backupDir, $"apply-ui-{stamp}.ps1");
        var sb = new StringBuilder();
        sb.AppendLine("$ErrorActionPreference = 'Continue'");
        foreach (var s in services)
        {
            string safeName = s.Name.Replace("'", "''");
            sb.AppendLine($"& sc.exe config '{safeName}' start= disabled | Out-Null");
            sb.AppendLine($"Stop-Service -Name '{safeName}' -Force -ErrorAction SilentlyContinue");
        }
        foreach (var a in autostarts)
        {
            string safeLoc = a.PathOrLocation.Replace("'", "''");
            string safeName = a.Name.Replace("'", "''");
            sb.AppendLine($"Remove-ItemProperty -Path '{safeLoc}' -Name '{safeName}' -ErrorAction SilentlyContinue");
        }
        await File.WriteAllTextAsync(tempScript, sb.ToString(), Encoding.UTF8);

        bool ran = await RunElevatedPowerShellScriptAsync(tempScript);
        return ran
            ? (true, $"Blocked {safeItems.Count} item(s). Backup saved to %LocalAppData%\\PowerOptimisation\\Backups.")
            : (false, "UAC elevation was canceled or failed.");
    }

    public static async Task<(bool Success, string Message)> RunRollbackAsync()
    {
        string backupDir = GetBackupDirectory();
        string rollbackPath = Path.Combine(backupDir, "rollback-services.ps1");
        if (!File.Exists(rollbackPath))
            return (false, "No rollback script found in %LocalAppData%\\PowerOptimisation\\Backups.");

        bool ran = await RunElevatedPowerShellScriptAsync(rollbackPath);
        return ran
            ? (true, "Rollback completed. All backed-up services and startup items were restored.")
            : (false, "Rollback was canceled or failed.");
    }

    private static void EnsureRollbackScript(string backupDir)
    {
        string rollbackPath = Path.Combine(backupDir, "rollback-services.ps1");
        if (File.Exists(rollbackPath)) return;

        const string content = """
#Requires -Version 5.1
#Requires -RunAsAdministrator
$ErrorActionPreference = 'Continue'
$backupDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$svcFile = Join-Path $backupDir 'services-backup.json'
if (Test-Path $svcFile) {
    $services = Get-Content $svcFile -Raw | ConvertFrom-Json
    foreach ($svc in $services) {
        $scStart = switch ($svc.StartMode) { 'Auto' { 'auto' } 'Manual' { 'demand' } 'Disabled' { 'disabled' } default { 'demand' } }
        & sc.exe config "$($svc.Name)" start= $scStart | Out-Null
        if ($svc.State -eq 'Running') { Start-Service -Name $svc.Name -ErrorAction SilentlyContinue }
    }
}
$autoFile = Join-Path $backupDir 'autostarts-backup.json'
if (Test-Path $autoFile) {
    $autostarts = Get-Content $autoFile -Raw | ConvertFrom-Json
    foreach ($a in $autostarts) {
        if (-not (Test-Path $a.Location)) { New-Item -Path $a.Location -Force | Out-Null }
        Set-ItemProperty -Path $a.Location -Name $a.Name -Value $a.Command
    }
}
""";
        File.WriteAllText(rollbackPath, content, Encoding.UTF8);
    }

    private static async Task<bool> RunElevatedPowerShellScriptAsync(string scriptPath)
    {
        return await Task.Run(() =>
        {
            try
            {
                using var proc = Process.Start(new ProcessStartInfo
                {
                    FileName = "powershell.exe",
                    Arguments = $"-NoProfile -ExecutionPolicy Bypass -File \"{scriptPath}\"",
                    UseShellExecute = true,
                    Verb = "runas",
                    WindowStyle = ProcessWindowStyle.Hidden
                });
                if (proc == null) return false;
                proc.WaitForExit();
                return proc.ExitCode == 0;
            }
            catch
            {
                return false;
            }
        });
    }

    private static string RunPowerShellOutput(string command)
    {
        try
        {
            using var proc = new Process();
            proc.StartInfo = new ProcessStartInfo
            {
                FileName = "powershell.exe",
                Arguments = $"-NoProfile -ExecutionPolicy Bypass -Command \"{command}\"",
                UseShellExecute = false,
                RedirectStandardOutput = true,
                RedirectStandardError = true,
                CreateNoWindow = true,
                StandardOutputEncoding = Encoding.UTF8
            };
            proc.Start();
            string output = proc.StandardOutput.ReadToEnd();
            proc.WaitForExit(10000);
            return output.Trim();
        }
        catch
        {
            return "";
        }
    }
}
