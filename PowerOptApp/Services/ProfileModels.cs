namespace PowerOpt.Services;

public enum PowerModeId
{
    None = 0,
    Eco = 1,
    Balanced60 = 2,
    Performance = 3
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

public sealed class ModeConfig
{
    /// <summary>0 = keep current refresh rate, otherwise target Hz (e.g. 60 or 120).</summary>
    public int TargetRefreshRateHz { get; set; } = 0;
    public PowerPlanOption PowerPlan { get; set; } = PowerPlanOption.Unchanged;
    public BatterySaverOption BatterySaver { get; set; } = BatterySaverOption.Unchanged;
    public CpuBoostOption CpuBoost { get; set; } = CpuBoostOption.Unchanged;
    public TransparencyOption Transparency { get; set; } = TransparencyOption.Unchanged;

    public ModeConfig Clone() => new()
    {
        TargetRefreshRateHz = TargetRefreshRateHz,
        PowerPlan = PowerPlan,
        BatterySaver = BatterySaver,
        CpuBoost = CpuBoost,
        Transparency = Transparency
    };

    public string BuildSummary()
    {
        var parts = new List<string>(4)
        {
            TargetRefreshRateHz > 0 ? $"{TargetRefreshRateHz} Hz" : "Hz unchanged",
            PowerPlan switch
            {
                PowerPlanOption.PowerSaver => "Power Saver",
                PowerPlanOption.Balanced => "Balanced",
                PowerPlanOption.BestPerformance => "Best Performance",
                _ => "Plan unchanged"
            },
            BatterySaver switch
            {
                BatterySaverOption.EnableAlways => "Battery Saver on",
                BatterySaverOption.Default20 => "Battery Saver default",
                BatterySaverOption.DisableAlways => "Battery Saver off",
                _ => "BS unchanged"
            }
        };
        if (CpuBoost == CpuBoostOption.Disable) parts.Add("Boost off");
        return string.Join(" · ", parts);
    }
}

public sealed class UserProfile
{
    public string Name { get; set; } = "Default";
    public ModeConfig Eco { get; set; } = new();
    public ModeConfig Balanced60 { get; set; } = new();
    public ModeConfig Performance { get; set; } = new();

    public PowerModeId AutoOnUnplug { get; set; } = PowerModeId.None;
    public PowerModeId AutoOnPlug { get; set; } = PowerModeId.None;
    public bool MinimizeToTray { get; set; } = true;
    public bool CloseToTray { get; set; } = false;

    public ModeConfig GetModeConfig(PowerModeId mode) => mode switch
    {
        PowerModeId.Eco => Eco,
        PowerModeId.Balanced60 => Balanced60,
        PowerModeId.Performance => Performance,
        _ => new ModeConfig()
    };

    public UserProfile CloneWithName(string newName) => new()
    {
        Name = newName,
        Eco = Eco.Clone(),
        Balanced60 = Balanced60.Clone(),
        Performance = Performance.Clone(),
        AutoOnUnplug = AutoOnUnplug,
        AutoOnPlug = AutoOnPlug,
        MinimizeToTray = MinimizeToTray,
        CloseToTray = CloseToTray
    };

    public static UserProfile CreateNeutralDefault() => new()
    {
        Name = "Default (Neutral)",
        Eco = new ModeConfig
        {
            TargetRefreshRateHz = 60,
            PowerPlan = PowerPlanOption.PowerSaver,
            BatterySaver = BatterySaverOption.EnableAlways,
            CpuBoost = CpuBoostOption.Disable,
            Transparency = TransparencyOption.Disable
        },
        Balanced60 = new ModeConfig
        {
            TargetRefreshRateHz = 60,
            PowerPlan = PowerPlanOption.Balanced,
            BatterySaver = BatterySaverOption.Default20,
            CpuBoost = CpuBoostOption.Enable,
            Transparency = TransparencyOption.Restore
        },
        Performance = new ModeConfig
        {
            TargetRefreshRateHz = 120,
            PowerPlan = PowerPlanOption.BestPerformance,
            BatterySaver = BatterySaverOption.DisableAlways,
            CpuBoost = CpuBoostOption.Enable,
            Transparency = TransparencyOption.Restore
        },
        AutoOnUnplug = PowerModeId.None,
        AutoOnPlug = PowerModeId.None,
        MinimizeToTray = true,
        CloseToTray = false
    };

    public static UserProfile CreateMaxBatteryPreset() => new()
    {
        Name = "Max Battery",
        Eco = new ModeConfig
        {
            TargetRefreshRateHz = 60,
            PowerPlan = PowerPlanOption.PowerSaver,
            BatterySaver = BatterySaverOption.EnableAlways,
            CpuBoost = CpuBoostOption.Disable,
            Transparency = TransparencyOption.Disable
        },
        Balanced60 = new ModeConfig
        {
            TargetRefreshRateHz = 60,
            PowerPlan = PowerPlanOption.Balanced,
            BatterySaver = BatterySaverOption.Default20,
            CpuBoost = CpuBoostOption.Enable,
            Transparency = TransparencyOption.Restore
        },
        Performance = new ModeConfig
        {
            TargetRefreshRateHz = 120,
            PowerPlan = PowerPlanOption.BestPerformance,
            BatterySaver = BatterySaverOption.DisableAlways,
            CpuBoost = CpuBoostOption.Enable,
            Transparency = TransparencyOption.Restore
        },
        AutoOnUnplug = PowerModeId.Eco,
        AutoOnPlug = PowerModeId.Balanced60,
        MinimizeToTray = true,
        CloseToTray = false
    };

    public static UserProfile CreateGamingDockedPreset() => new()
    {
        Name = "Gaming / Docked",
        Eco = new ModeConfig
        {
            TargetRefreshRateHz = 60,
            PowerPlan = PowerPlanOption.PowerSaver,
            BatterySaver = BatterySaverOption.EnableAlways,
            CpuBoost = CpuBoostOption.Disable,
            Transparency = TransparencyOption.Disable
        },
        Balanced60 = new ModeConfig
        {
            TargetRefreshRateHz = 60,
            PowerPlan = PowerPlanOption.Balanced,
            BatterySaver = BatterySaverOption.Default20,
            CpuBoost = CpuBoostOption.Enable,
            Transparency = TransparencyOption.Restore
        },
        Performance = new ModeConfig
        {
            TargetRefreshRateHz = 120,
            PowerPlan = PowerPlanOption.BestPerformance,
            BatterySaver = BatterySaverOption.DisableAlways,
            CpuBoost = CpuBoostOption.Enable,
            Transparency = TransparencyOption.Restore
        },
        AutoOnUnplug = PowerModeId.Balanced60,
        AutoOnPlug = PowerModeId.Performance,
        MinimizeToTray = true,
        CloseToTray = false
    };
}
