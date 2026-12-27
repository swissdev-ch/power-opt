using System.IO;
using System.Text.Json;

namespace PowerOpt.Services;

public sealed class AppSettings
{
    public int SchemaVersion { get; set; } = 2;
    public string ActiveProfileName { get; set; } = "Default (Neutral)";
    public PowerModeId ActiveMode { get; set; } = PowerModeId.None;
    public int? SavedTransparencyValue { get; set; } = null;
    public List<UserProfile> Profiles { get; set; } = new();

    private static readonly JsonSerializerOptions JsonOpts = new() { WriteIndented = true };

    private static readonly string SettingsPath = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "PowerOptimisation",
        "settings.json");

    public UserProfile GetActiveProfile()
    {
        EnsureProfiles();
        var match = Profiles.FirstOrDefault(p =>
            string.Equals(p.Name, ActiveProfileName, StringComparison.OrdinalIgnoreCase));
        if (match != null) return match;

        ActiveProfileName = Profiles[0].Name;
        return Profiles[0];
    }

    public static AppSettings Load()
    {
        try
        {
            if (File.Exists(SettingsPath))
            {
                var raw = File.ReadAllText(SettingsPath);
                using var doc = JsonDocument.Parse(raw);

                // Migrate legacy v1 flat settings into "My Profile"
                if (!doc.RootElement.TryGetProperty("Profiles", out _))
                {
                    var migrated = MigrateFromV1(doc.RootElement);
                    migrated.Save();
                    return migrated;
                }

                var loaded = JsonSerializer.Deserialize<AppSettings>(raw);
                if (loaded != null)
                {
                    loaded.EnsureProfiles();
                    return loaded;
                }
            }
        }
        catch
        {
            // Fall back to clean default profiles
        }

        var fresh = new AppSettings();
        fresh.EnsureProfiles();
        return fresh;
    }

    private static AppSettings MigrateFromV1(JsonElement root)
    {
        bool autoEco = root.TryGetProperty("AutoEcoOnUnplug", out var p1) && p1.GetBoolean();
        bool autoPower = root.TryGetProperty("AutoPowerOnPlug", out var p2) && p2.GetBoolean();
        bool ecoNoBoost = !root.TryGetProperty("EcoDisableCpuBoost", out var p3) || p3.GetBoolean();
        bool ecoNoTrans = !root.TryGetProperty("EcoDisableTransparency", out var p4) || p4.GetBoolean();
        int activeModeInt = root.TryGetProperty("ActiveMode", out var p5) && p5.TryGetInt32(out var am) ? am : 0;

        var myProfile = UserProfile.CreateNeutralDefault();
        myProfile.Name = "My Profile";
        myProfile.AutoOnUnplug = autoEco ? PowerModeId.Eco : PowerModeId.None;
        myProfile.AutoOnPlug = autoPower ? PowerModeId.Performance : PowerModeId.None;
        myProfile.Eco.CpuBoost = ecoNoBoost ? CpuBoostOption.Disable : CpuBoostOption.Unchanged;
        myProfile.Eco.Transparency = ecoNoTrans ? TransparencyOption.Disable : TransparencyOption.Unchanged;
        myProfile.MinimizeToTray = true;
        myProfile.CloseToTray = false;

        return new AppSettings
        {
            SchemaVersion = 2,
            ActiveProfileName = myProfile.Name,
            ActiveMode = Enum.IsDefined(typeof(PowerModeId), activeModeInt) ? (PowerModeId)activeModeInt : PowerModeId.None,
            Profiles = new List<UserProfile>
            {
                myProfile,
                UserProfile.CreateNeutralDefault(),
                UserProfile.CreateMaxBatteryPreset(),
                UserProfile.CreateGamingDockedPreset()
            }
        };
    }

    private void EnsureProfiles()
    {
        if (Profiles == null || Profiles.Count == 0)
        {
            Profiles = new List<UserProfile>
            {
                UserProfile.CreateNeutralDefault(),
                UserProfile.CreateMaxBatteryPreset(),
                UserProfile.CreateGamingDockedPreset()
            };
            ActiveProfileName = Profiles[0].Name;
        }
        foreach (var p in Profiles)
            p.EnsureAllModes();
    }

    public void Save()
    {
        try
        {
            var dir = Path.GetDirectoryName(SettingsPath);
            if (!string.IsNullOrEmpty(dir))
                Directory.CreateDirectory(dir);

            File.WriteAllText(SettingsPath, JsonSerializer.Serialize(this, JsonOpts));
        }
        catch
        {
            // Ignore if filesystem is locked
        }
    }

    public static void ExportProfile(UserProfile profile, string filePath)
    {
        File.WriteAllText(filePath, JsonSerializer.Serialize(profile, JsonOpts));
    }

    public static UserProfile? ImportProfile(string filePath)
    {
        var raw = File.ReadAllText(filePath);
        return JsonSerializer.Deserialize<UserProfile>(raw);
    }
}
