namespace PowerOpt.Services;

public enum PowerModeId
{
    None = 0,
    Eco = 1,
    Balanced60 = 2,
    Performance = 3,
    Entertainment = 4
}

public enum PowerPlanOption
{
    Unchanged = 0,
    PowerSaver = 1,
    Balanced = 2,
    BestPerformance = 3
}

public enum BatterySaverOption
{
    Unchanged = 0,
    EnableAlways = 1,
    Default20 = 2,
    DisableAlways = 3
}

public enum CpuBoostOption
{
    Unchanged = 0,
    Disable = 1,
    Enable = 2
}

public enum TransparencyOption
{
    Unchanged = 0,
    Disable = 1,
    Restore = 2
}

public enum HdrOption
{
    Unchanged = 0,
    Enable = 1,
    Disable = 2
}

public sealed class ModeConfig
{
    /// <summary>0 = unchanged, otherwise target Hz (e.g. 60, 120, 144).</summary>
    public int TargetRefreshRateHz { get; set; } = 0;
    public HdrOption Hdr { get; set; } = HdrOption.Unchanged;
    public PowerPlanOption PowerPlan { get; set; } = PowerPlanOption.Unchanged;
    public BatterySaverOption BatterySaver { get; set; } = BatterySaverOption.Unchanged;
    public CpuBoostOption CpuBoost { get; set; } = CpuBoostOption.Unchanged;
    /// <summary>0 = unchanged, otherwise 50..100 (% max processor state via PROCTHROTTLEMAX).</summary>
    public int MaxCpuStatePercent { get; set; } = 0;
    public TransparencyOption Transparency { get; set; } = TransparencyOption.Unchanged;
    /// <summary>-1 = unchanged (respects ambient light sensor / user setting), otherwise 0..100.</summary>
    public int BrightnessPercent { get; set; } = -1;

    public ModeConfig Clone() => new()
    {
        TargetRefreshRateHz = TargetRefreshRateHz,
        Hdr = Hdr,
        PowerPlan = PowerPlan,
        BatterySaver = BatterySaver,
        CpuBoost = CpuBoost,
        MaxCpuStatePercent = MaxCpuStatePercent,
        Transparency = Transparency,
        BrightnessPercent = BrightnessPercent
    };

    public string BuildSummary()
    {
        var parts = new List<string>(5);
        parts.Add(TargetRefreshRateHz > 0 ? $"{TargetRefreshRateHz} Hz" : "Hz unchanged");
        if (Hdr == HdrOption.Enable) parts.Add("HDR on");
        else if (Hdr == HdrOption.Disable) parts.Add("HDR off");

        parts.Add(PowerPlan switch
        {
            PowerPlanOption.PowerSaver => "Power Saver",
            PowerPlanOption.Balanced => "Balanced",
            PowerPlanOption.BestPerformance => "Best Performance",
            _ => "Plan unchanged"
        });

        if (BatterySaver == BatterySaverOption.EnableAlways) parts.Add("Battery Saver on");
        else if (BatterySaver == BatterySaverOption.DisableAlways) parts.Add("Battery Saver off");

        if (CpuBoost == CpuBoostOption.Disable) parts.Add("Boost off");
        if (MaxCpuStatePercent is > 0 and < 100) parts.Add($"CPU {MaxCpuStatePercent}%");
        if (BrightnessPercent >= 0) parts.Add($"Bright {BrightnessPercent}%");

        return string.Join(" · ", parts);
    }
}

public sealed class UserProfile
{
    public string Name { get; set; } = "Default";
    public ModeConfig Eco { get; set; } = new();
    public ModeConfig Entertainment { get; set; } = CreateDefaultEntertainmentMode();
    public ModeConfig Balanced60 { get; set; } = new();
    public ModeConfig Performance { get; set; } = new();

    public PowerModeId AutoOnUnplug { get; set; } = PowerModeId.None;
    public PowerModeId AutoOnPlug { get; set; } = PowerModeId.None;
    public bool MinimizeToTray { get; set; } = true;
    public bool CloseToTray { get; set; } = false;

    public ModeConfig GetModeConfig(PowerModeId mode) => mode switch
    {
        PowerModeId.Eco => Eco,
        PowerModeId.Entertainment => Entertainment ??= CreateDefaultEntertainmentMode(),
        PowerModeId.Balanced60 => Balanced60,
        PowerModeId.Performance => Performance,
        _ => new ModeConfig()
    };

    public void EnsureAllModes()
    {
        Eco ??= CreateDefaultEcoMode();
        Entertainment ??= CreateDefaultEntertainmentMode();
        Balanced60 ??= CreateDefaultBalancedMode();
        Performance ??= CreateDefaultPerformanceMode();
    }

    public UserProfile CloneWithName(string newName) => new()
    {
        Name = newName,
        Eco = Eco.Clone(),
        Entertainment = (Entertainment ?? CreateDefaultEntertainmentMode()).Clone(),
        Balanced60 = Balanced60.Clone(),
        Performance = Performance.Clone(),
        AutoOnUnplug = AutoOnUnplug,
        AutoOnPlug = AutoOnPlug,
        MinimizeToTray = MinimizeToTray,
        CloseToTray = CloseToTray
    };

    public static ModeConfig CreateDefaultEcoMode() => new()
    {
        TargetRefreshRateHz = 60,
        Hdr = HdrOption.Disable,
        PowerPlan = PowerPlanOption.PowerSaver,
        BatterySaver = BatterySaverOption.EnableAlways,
        CpuBoost = CpuBoostOption.Disable,
        MaxCpuStatePercent = 70,
        Transparency = TransparencyOption.Disable,
        BrightnessPercent = -1
    };

    /// <summary>
    /// Entertainment (Netflix, Disney+, movies): Best display quality (HDR on, 60 Hz)
    /// while saving as much CPU/system power as possible.
    /// </summary>
    public static ModeConfig CreateDefaultEntertainmentMode() => new()
    {
        TargetRefreshRateHz = 60,
        Hdr = HdrOption.Enable,
        PowerPlan = PowerPlanOption.PowerSaver,
        BatterySaver = BatterySaverOption.Default20, // Keeps HDR bright & active while CPU stays throttled
        CpuBoost = CpuBoostOption.Disable,
        MaxCpuStatePercent = 70,
        Transparency = TransparencyOption.Disable,
        BrightnessPercent = -1
    };

    public static ModeConfig CreateDefaultBalancedMode() => new()
    {
        TargetRefreshRateHz = 60,
        Hdr = HdrOption.Unchanged,
        PowerPlan = PowerPlanOption.Balanced,
        BatterySaver = BatterySaverOption.Default20,
        CpuBoost = CpuBoostOption.Enable,
        MaxCpuStatePercent = 100,
        Transparency = TransparencyOption.Restore,
        BrightnessPercent = -1
    };

    public static ModeConfig CreateDefaultPerformanceMode() => new()
    {
        TargetRefreshRateHz = 120,
        Hdr = HdrOption.Unchanged,
        PowerPlan = PowerPlanOption.BestPerformance,
        BatterySaver = BatterySaverOption.DisableAlways,
        CpuBoost = CpuBoostOption.Enable,
        MaxCpuStatePercent = 100,
        Transparency = TransparencyOption.Restore,
        BrightnessPercent = -1
    };

    public static UserProfile CreateNeutralDefault() => new()
    {
        Name = "Default (Neutral)",
        Eco = CreateDefaultEcoMode(),
        Entertainment = CreateDefaultEntertainmentMode(),
        Balanced60 = CreateDefaultBalancedMode(),
        Performance = CreateDefaultPerformanceMode(),
        AutoOnUnplug = PowerModeId.None,
        AutoOnPlug = PowerModeId.None,
        MinimizeToTray = true,
        CloseToTray = false
    };

    public static UserProfile CreateMaxBatteryPreset() => new()
    {
        Name = "Max Battery",
        Eco = CreateDefaultEcoMode(),
        Entertainment = CreateDefaultEntertainmentMode(),
        Balanced60 = CreateDefaultBalancedMode(),
        Performance = CreateDefaultPerformanceMode(),
        AutoOnUnplug = PowerModeId.Eco,
        AutoOnPlug = PowerModeId.Balanced60,
        MinimizeToTray = true,
        CloseToTray = false
    };

    public static UserProfile CreateGamingDockedPreset() => new()
    {
        Name = "Gaming / Docked",
        Eco = CreateDefaultEcoMode(),
        Entertainment = CreateDefaultEntertainmentMode(),
        Balanced60 = CreateDefaultBalancedMode(),
        Performance = CreateDefaultPerformanceMode(),
        AutoOnUnplug = PowerModeId.Balanced60,
        AutoOnPlug = PowerModeId.Performance,
        MinimizeToTray = true,
        CloseToTray = false
    };
}
