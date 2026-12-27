using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Media;
using Microsoft.Win32;
using PowerOpt.Services;

namespace PowerOpt;

public partial class MainWindow : Window
{
    private const int DWMWA_USE_IMMERSIVE_DARK_MODE = 20;
    private const int DWMWA_CAPTION_COLOR = 35;
    private const int WM_SYSCOMMAND = 0x0112;
    private const int SC_MINIMIZE = 0xF020;

    [DllImport("dwmapi.dll")]
    private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

    private static readonly SolidColorBrush BrushTransparent = Brushes.Transparent;
    private static readonly SolidColorBrush BrushActiveBar   = new(Color.FromRgb(0xF4, 0xF4, 0xF5));
    private static readonly SolidColorBrush BrushRowIdle     = new(Color.FromRgb(0x0A, 0x0A, 0x0A));
    private static readonly SolidColorBrush BrushRowActive   = new(Color.FromRgb(0x14, 0x14, 0x14));
    private static readonly SolidColorBrush BrushBorderIdle  = new(Color.FromRgb(0x20, 0x20, 0x20));
    private static readonly SolidColorBrush BrushBorderAct   = new(Color.FromRgb(0x3F, 0x3F, 0x46));
    private static readonly SolidColorBrush BrushTextMuted   = new(Color.FromRgb(0x71, 0x71, 0x7A));

    private sealed record ChoiceItem<T>(T Value, string Label)
    {
        public override string ToString() => Label;
    }

    private readonly AppSettings _settings;
    private readonly bool _startedMinimized;
    private ObservableCollection<ScanItem>? _scanItems;
    private NativeTrayIcon? _trayIcon;
    private HwndSource? _hwndSource;
    private bool _isUpdatingUi = true;
    private bool _settingsOpen;
    private bool _logOpen;
    private bool _allowRealClose;
    private bool _lastAcOnline;
    private PowerModeId _editingMode = PowerModeId.Eco;

    public MainWindow(bool startMinimized = false)
    {
        BrushActiveBar.Freeze();
        BrushRowIdle.Freeze();
        BrushRowActive.Freeze();
        BrushBorderIdle.Freeze();
        BrushBorderAct.Freeze();
        BrushTextMuted.Freeze();

        _startedMinimized = startMinimized;
        InitializeComponent();

        _settings = AppSettings.Load();
        _lastAcOnline = NativeSystem.GetPowerInfo().IsAcOnline;

        PopulateStaticDropdowns();
        RefreshProfileListAndBindUi();
        SelectSettingsSubTab(0);
        SelectEditingMode(PowerModeId.Eco);

        _isUpdatingUi = false;
        UpdateActiveModeVisuals();
        RefreshLiveStatus();

        SourceInitialized += MainWindow_SourceInitialized;
        Closing += MainWindow_Closing;
        Closed += MainWindow_Closed;
    }

    private void PopulateStaticDropdowns()
    {
        var disp = DisplayService.GetCurrentMode();
        var hzChoices = new List<ChoiceItem<int>> { new(0, "Unchanged") };
        var rates = disp.SupportedRates.Count > 0 ? disp.SupportedRates : new[] { 60, 120 };
        foreach (int r in rates)
            hzChoices.Add(new ChoiceItem<int>(r, $"{r} Hz"));
        CmbModeHz.ItemsSource = hzChoices;

        CmbModeHdr.ItemsSource = new[]
        {
            new ChoiceItem<HdrOption>(HdrOption.Unchanged, "Unchanged"),
            new ChoiceItem<HdrOption>(HdrOption.Enable, "Enable (HDR On)"),
            new ChoiceItem<HdrOption>(HdrOption.Disable, "Disable (SDR)")
        };

        CmbModePlan.ItemsSource = new[]
        {
            new ChoiceItem<PowerPlanOption>(PowerPlanOption.Unchanged, "Unchanged"),
            new ChoiceItem<PowerPlanOption>(PowerPlanOption.PowerSaver, "Power Saver (Best Efficiency)"),
            new ChoiceItem<PowerPlanOption>(PowerPlanOption.Balanced, "Balanced"),
            new ChoiceItem<PowerPlanOption>(PowerPlanOption.BestPerformance, "Best Performance / High Perf")
        };

        CmbModeBatterySaver.ItemsSource = new[]
        {
            new ChoiceItem<BatterySaverOption>(BatterySaverOption.Unchanged, "Unchanged"),
            new ChoiceItem<BatterySaverOption>(BatterySaverOption.EnableAlways, "Enable (100% on battery)"),
            new ChoiceItem<BatterySaverOption>(BatterySaverOption.Default20, "Windows Default (20%)"),
            new ChoiceItem<BatterySaverOption>(BatterySaverOption.DisableAlways, "Disable (0%)")
        };

        CmbModeCpuBoost.ItemsSource = new[]
        {
            new ChoiceItem<CpuBoostOption>(CpuBoostOption.Unchanged, "Unchanged"),
            new ChoiceItem<CpuBoostOption>(CpuBoostOption.Disable, "Disable (quiet & efficient)"),
            new ChoiceItem<CpuBoostOption>(CpuBoostOption.Enable, "Enable (Windows default)")
        };

        CmbModeMaxCpu.ItemsSource = new[]
        {
            new ChoiceItem<int>(0, "Unchanged"),
            new ChoiceItem<int>(50, "50% (ultra-quiet)"),
            new ChoiceItem<int>(60, "60%"),
            new ChoiceItem<int>(70, "70% (recommended for Eco / Video)"),
            new ChoiceItem<int>(80, "80%"),
            new ChoiceItem<int>(90, "90%"),
            new ChoiceItem<int>(100, "100% (Full CPU)")
        };

        CmbModeTransparency.ItemsSource = new[]
        {
            new ChoiceItem<TransparencyOption>(TransparencyOption.Unchanged, "Unchanged"),
            new ChoiceItem<TransparencyOption>(TransparencyOption.Disable, "Disable (reduces GPU/DWM load)"),
            new ChoiceItem<TransparencyOption>(TransparencyOption.Restore, "Restore original setting")
        };

        CmbModeBrightness.ItemsSource = new[]
        {
            new ChoiceItem<int>(-1, "Unchanged (Ambient / Manual)"),
            new ChoiceItem<int>(20, "20%"),
            new ChoiceItem<int>(35, "35%"),
            new ChoiceItem<int>(50, "50%"),
            new ChoiceItem<int>(70, "70%"),
            new ChoiceItem<int>(85, "85%"),
            new ChoiceItem<int>(100, "100%")
        };

        var autoChoices = new[]
        {
            new ChoiceItem<PowerModeId>(PowerModeId.None, "Off (Windows Default)"),
            new ChoiceItem<PowerModeId>(PowerModeId.Eco, "Eco Mode"),
            new ChoiceItem<PowerModeId>(PowerModeId.Entertainment, "Entertainment"),
            new ChoiceItem<PowerModeId>(PowerModeId.Balanced60, "Balanced"),
            new ChoiceItem<PowerModeId>(PowerModeId.Performance, "Performance")
        };
        CmbAutoUnplug.ItemsSource = autoChoices;
        CmbAutoPlug.ItemsSource = autoChoices;
    }

    private void MainWindow_SourceInitialized(object? sender, EventArgs e)
    {
        var hwnd = new WindowInteropHelper(this).Handle;

        try
        {
            int dark = 1;
            DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, ref dark, sizeof(int));
            int blackCaption = 0x00000000;
            DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, ref blackCaption, sizeof(int));
        }
        catch { }

        _hwndSource = HwndSource.FromHwnd(hwnd);
        _hwndSource?.AddHook(WndProc);

        var profile = _settings.GetActiveProfile();
        if (profile.MinimizeToTray || profile.CloseToTray || _startedMinimized)
            EnsureTrayIcon(hwnd);

        EvaluateAutoRules("Startup", forceCheck: true);

        if (_startedMinimized)
            MinimizeToTrayNow();
    }

    private IntPtr WndProc(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool handled)
    {
        if (msg == WM_SYSCOMMAND && (wParam.ToInt32() & 0xFFF0) == SC_MINIMIZE)
        {
            if (_settings.GetActiveProfile().MinimizeToTray)
            {
                handled = true;
                Dispatcher.BeginInvoke(MinimizeToTrayNow);
                return IntPtr.Zero;
            }
        }
        else if (msg == NativeSystem.WM_POWERBROADCAST && wParam.ToInt32() == NativeSystem.PBT_APMPOWERSTATUSCHANGE)
        {
            Dispatcher.BeginInvoke(() => EvaluateAutoRules("Power Event", forceCheck: false));
        }
        else if (msg == NativeTrayIcon.WM_TRAYICON)
        {
            _trayIcon?.HandleTrayMessage(lParam);
            handled = true;
        }
        return IntPtr.Zero;
    }

    private void MinimizeToTrayNow()
    {
        var hwnd = new WindowInteropHelper(this).Handle;
        EnsureTrayIcon(hwnd);
        ShowInTaskbar = false;
        Hide();
        NativeSystem.TrimMemory();
    }

    private void RestoreFromTray()
    {
        ShowInTaskbar = true;
        Show();
        WindowState = WindowState.Normal;
        Activate();
        RefreshLiveStatus();
    }

    private void MainWindow_Closing(object? sender, CancelEventArgs e)
    {
        if (!_allowRealClose && _settings.GetActiveProfile().CloseToTray)
        {
            e.Cancel = true;
            MinimizeToTrayNow();
        }
    }

    private void MainWindow_Closed(object? sender, EventArgs e)
    {
        _hwndSource?.RemoveHook(WndProc);
        DisposeTrayIcon();
    }

    private void EnsureTrayIcon(IntPtr hwnd)
    {
        if (_trayIcon != null || hwnd == IntPtr.Zero) return;
        _trayIcon = new NativeTrayIcon(hwnd, _settings.ActiveMode);
        _trayIcon.ModeSelected += mode => Dispatcher.Invoke(() => ApplyMode(mode, "Tray"));
        _trayIcon.OpenRequested += () => Dispatcher.Invoke(RestoreFromTray);
        _trayIcon.ExitRequested += () => Dispatcher.Invoke(() =>
        {
            _allowRealClose = true;
            Close();
        });
    }

    private void DisposeTrayIcon()
    {
        _trayIcon?.Dispose();
        _trayIcon = null;
    }

    private void SyncTrayVisibility()
    {
        var p = _settings.GetActiveProfile();
        if (p.MinimizeToTray || p.CloseToTray)
        {
            var hwnd = new WindowInteropHelper(this).Handle;
            if (hwnd != IntPtr.Zero) EnsureTrayIcon(hwnd);
        }
        else if (IsVisible)
        {
            DisposeTrayIcon();
        }
    }

    private void EvaluateAutoRules(string source, bool forceCheck)
    {
        var power = NativeSystem.GetPowerInfo();
        RefreshLiveStatus();

        bool changed = power.IsAcOnline != _lastAcOnline;
        _lastAcOnline = power.IsAcOnline;

        if (!forceCheck && !changed) return;

        var profile = _settings.GetActiveProfile();
        var targetMode = power.IsAcOnline ? profile.AutoOnPlug : profile.AutoOnUnplug;

        if (targetMode != PowerModeId.None && _settings.ActiveMode != targetMode)
        {
            ApplyMode(targetMode, power.IsAcOnline ? $"{source} · Auto-AC" : $"{source} · Auto-DC");
        }
    }

    private void RefreshLiveStatus()
    {
        var disp = DisplayService.GetCurrentMode();
        var hdr = HdrService.GetPrimaryHdrStatus();
        var pwr = NativeSystem.GetPowerInfo();

        var parts = new List<string>(4);
        parts.Add(disp.Width > 0 ? $"{disp.Width} × {disp.Height} · {disp.RefreshRateHz} Hz" : "Display unavailable");
        if (hdr.Supported) parts.Add(hdr.Enabled ? "HDR On" : "HDR Off");

        string pwrPart = pwr.IsAcOnline ? "AC Power" : "Battery";
        if (pwr.BatteryPercent >= 0) pwrPart += $" {pwr.BatteryPercent}%";
        parts.Add(pwrPart);

        HeaderMetaText.Text = string.Join("  ·  ", parts);
    }

    private void UpdateActiveModeVisuals()
    {
        var profile = _settings.GetActiveProfile();
        ActiveProfileBadge.Text = $"· {profile.Name}";
        SubEco.Text = profile.Eco.BuildSummary();
        SubEntertainment.Text = profile.Entertainment.BuildSummary();
        SubBalanced.Text = profile.Balanced60.BuildSummary();
        SubPerf.Text = profile.Performance.BuildSummary();

        SetRowState(RowEco, IndEco, BadgeEco, _settings.ActiveMode == PowerModeId.Eco);
        SetRowState(RowEntertainment, IndEntertainment, BadgeEntertainment, _settings.ActiveMode == PowerModeId.Entertainment);
        SetRowState(RowBalanced, IndBalanced, BadgeBalanced, _settings.ActiveMode == PowerModeId.Balanced60);
        SetRowState(RowPerf, IndPerf, BadgePerf, _settings.ActiveMode == PowerModeId.Performance);
        SetRowState(RowOff, IndOff, BadgeOff, _settings.ActiveMode == PowerModeId.None);
        _trayIcon?.UpdateMode(_settings.ActiveMode);
    }

    private static void SetRowState(Button row, Border indicator, TextBlock badge, bool active)
    {
        row.Background = active ? BrushRowActive : BrushRowIdle;
        row.BorderBrush = active ? BrushBorderAct : BrushBorderIdle;
        indicator.Background = active ? BrushActiveBar : BrushTransparent;
        badge.Visibility = active ? Visibility.Visible : Visibility.Collapsed;
    }

    private void ApplyMode(PowerModeId mode, string source)
    {
        DisplayChangeResult? dispRes = null;
        PowerActionResult pwrRes;

        if (mode == PowerModeId.None)
        {
            AppendLog($"[{source}] Off (Windows Default)...");
            pwrRes = PowerProfileService.ResetToWindowsDefault(_settings);
        }
        else
        {
            var profile = _settings.GetActiveProfile();
            var cfg = profile.GetModeConfig(mode);
            string label = mode switch
            {
                PowerModeId.Eco => "Eco Mode",
                PowerModeId.Entertainment => "Entertainment",
                PowerModeId.Balanced60 => "Balanced",
                PowerModeId.Performance => "Performance",
                _ => "Mode"
            };

            AppendLog($"[{source}] {label} ({profile.Name})...");
            if (cfg.TargetRefreshRateHz > 0)
            {
                dispRes = DisplayService.SetRefreshRate(cfg.TargetRefreshRateHz);
                AppendLog($"  {dispRes.Message}");
            }
            pwrRes = PowerProfileService.ApplyModeConfig(cfg, label, _settings);
        }

        foreach (var line in pwrRes.Details)
            AppendLog($"  {line}");

        _settings.ActiveMode = mode;
        _settings.Save();
        UpdateActiveModeVisuals();
        RefreshLiveStatus();

        ToastText.Text = (dispRes != null && !dispRes.Success)
            ? $"{dispRes.Message} · {pwrRes.Summary}"
            : pwrRes.Summary;
    }

    private void BtnEco_Click(object sender, RoutedEventArgs e) => ApplyMode(PowerModeId.Eco, "Manual");
    private void BtnEntertainment_Click(object sender, RoutedEventArgs e) => ApplyMode(PowerModeId.Entertainment, "Manual");
    private void BtnBalanced60_Click(object sender, RoutedEventArgs e) => ApplyMode(PowerModeId.Balanced60, "Manual");
    private void BtnPerf_Click(object sender, RoutedEventArgs e) => ApplyMode(PowerModeId.Performance, "Manual");
    private void BtnDisableMode_Click(object sender, RoutedEventArgs e) => ApplyMode(PowerModeId.None, "Manual");

    private void BtnSettingsToggle_Click(object sender, RoutedEventArgs e)
    {
        _settingsOpen = !_settingsOpen;
        MainView.Visibility = _settingsOpen ? Visibility.Collapsed : Visibility.Visible;
        SettingsView.Visibility = _settingsOpen ? Visibility.Visible : Visibility.Collapsed;
    }

    private void BtnLogToggle_Click(object sender, RoutedEventArgs e)
    {
        _logOpen = !_logOpen;
        LogBox.Visibility = _logOpen ? Visibility.Visible : Visibility.Collapsed;
        BtnLogToggle.Content = _logOpen ? "Hide Log" : "Log";
    }

    private void SettingsTab_Click(object sender, RoutedEventArgs e)
    {
        if (sender == TabProfiles) SelectSettingsSubTab(0);
        else if (sender == TabBehavior) SelectSettingsSubTab(1);
        else if (sender == TabScan) SelectSettingsSubTab(2);
    }

    private void SelectSettingsSubTab(int index)
    {
        PanelProfiles.Visibility = index == 0 ? Visibility.Visible : Visibility.Collapsed;
        PanelBehavior.Visibility = index == 1 ? Visibility.Visible : Visibility.Collapsed;
        PanelScan.Visibility = index == 2 ? Visibility.Visible : Visibility.Collapsed;

        SetSubTabVisual(TabProfiles, index == 0);
        SetSubTabVisual(TabBehavior, index == 1);
        SetSubTabVisual(TabScan, index == 2);
    }

    private static void SetSubTabVisual(Button tab, bool active)
    {
        tab.Foreground = active ? BrushActiveBar : BrushTextMuted;
        tab.BorderBrush = active ? BrushActiveBar : BrushTransparent;
    }

    private void RefreshProfileListAndBindUi()
    {
        _isUpdatingUi = true;
        var active = _settings.GetActiveProfile();

        CmbProfile.ItemsSource = null;
        CmbProfile.ItemsSource = _settings.Profiles.Select(p => p.Name).ToList();
        CmbProfile.SelectedItem = active.Name;
        BtnDeleteProfile.IsEnabled = _settings.Profiles.Count > 1;

        SelectChoice(CmbAutoUnplug, active.AutoOnUnplug);
        SelectChoice(CmbAutoPlug, active.AutoOnPlug);
        TglMinimizeToTray.IsChecked = active.MinimizeToTray;
        TglCloseToTray.IsChecked = active.CloseToTray;
        TglAutostart.IsChecked = AutostartService.IsEnabled();

        BindEditingModeControls();
        _isUpdatingUi = false;
        UpdateActiveModeVisuals();
        SyncTrayVisibility();
    }

    private void CmbProfile_SelectionChanged(object sender, SelectionChangedEventArgs e)
    {
        if (_isUpdatingUi || CmbProfile.SelectedItem is not string selectedName) return;
        _settings.ActiveProfileName = selectedName;
        _settings.Save();
        RefreshProfileListAndBindUi();
        EvaluateAutoRules("Profile Switch", forceCheck: true);
        ToastText.Text = $"Loaded profile \"{selectedName}\".";
    }

    private void EditModeTab_Click(object sender, RoutedEventArgs e)
    {
        if (sender == BtnEditEco) SelectEditingMode(PowerModeId.Eco);
        else if (sender == BtnEditEntertainment) SelectEditingMode(PowerModeId.Entertainment);
        else if (sender == BtnEditBalanced) SelectEditingMode(PowerModeId.Balanced60);
        else if (sender == BtnEditPerf) SelectEditingMode(PowerModeId.Performance);
    }

    private void SelectEditingMode(PowerModeId mode)
    {
        _editingMode = mode;
        BtnEditEco.BorderBrush = mode == PowerModeId.Eco ? BrushActiveBar : BrushBorderIdle;
        BtnEditEntertainment.BorderBrush = mode == PowerModeId.Entertainment ? BrushActiveBar : BrushBorderIdle;
        BtnEditBalanced.BorderBrush = mode == PowerModeId.Balanced60 ? BrushActiveBar : BrushBorderIdle;
        BtnEditPerf.BorderBrush = mode == PowerModeId.Performance ? BrushActiveBar : BrushBorderIdle;

        _isUpdatingUi = true;
        BindEditingModeControls();
        _isUpdatingUi = false;
    }

    private void BindEditingModeControls()
    {
        var cfg = _settings.GetActiveProfile().GetModeConfig(_editingMode);
        SelectChoice(CmbModeHz, cfg.TargetRefreshRateHz);
        SelectChoice(CmbModeHdr, cfg.Hdr);
        SelectChoice(CmbModePlan, cfg.PowerPlan);
        SelectChoice(CmbModeBatterySaver, cfg.BatterySaver);
        SelectChoice(CmbModeCpuBoost, cfg.CpuBoost);
        SelectChoice(CmbModeMaxCpu, cfg.MaxCpuStatePercent);
        SelectChoice(CmbModeTransparency, cfg.Transparency);
        SelectChoice(CmbModeBrightness, cfg.BrightnessPercent);
    }

    private void ModeConfig_Changed(object sender, SelectionChangedEventArgs e)
    {
        if (_isUpdatingUi) return;

        var cfg = _settings.GetActiveProfile().GetModeConfig(_editingMode);
        if (CmbModeHz.SelectedItem is ChoiceItem<int> hz) cfg.TargetRefreshRateHz = hz.Value;
        if (CmbModeHdr.SelectedItem is ChoiceItem<HdrOption> hdr) cfg.Hdr = hdr.Value;
        if (CmbModePlan.SelectedItem is ChoiceItem<PowerPlanOption> pl) cfg.PowerPlan = pl.Value;
        if (CmbModeBatterySaver.SelectedItem is ChoiceItem<BatterySaverOption> bs) cfg.BatterySaver = bs.Value;
        if (CmbModeCpuBoost.SelectedItem is ChoiceItem<CpuBoostOption> cb) cfg.CpuBoost = cb.Value;
        if (CmbModeMaxCpu.SelectedItem is ChoiceItem<int> cpu) cfg.MaxCpuStatePercent = cpu.Value;
        if (CmbModeTransparency.SelectedItem is ChoiceItem<TransparencyOption> tr) cfg.Transparency = tr.Value;
        if (CmbModeBrightness.SelectedItem is ChoiceItem<int> br) cfg.BrightnessPercent = br.Value;

        _settings.Save();
        UpdateActiveModeVisuals();
        ToastText.Text = "Profile setting saved.";
    }

    private void BehaviorSetting_Changed(object sender, SelectionChangedEventArgs e)
    {
        if (_isUpdatingUi) return;

        var profile = _settings.GetActiveProfile();
        if (CmbAutoUnplug.SelectedItem is ChoiceItem<PowerModeId> dc) profile.AutoOnUnplug = dc.Value;
        if (CmbAutoPlug.SelectedItem is ChoiceItem<PowerModeId> ac) profile.AutoOnPlug = ac.Value;

        _settings.Save();
        EvaluateAutoRules("Rule", forceCheck: true);
        ToastText.Text = "Auto-rule saved.";
    }

    private void BehaviorToggle_Changed(object sender, RoutedEventArgs e)
    {
        if (_isUpdatingUi) return;

        var profile = _settings.GetActiveProfile();
        profile.MinimizeToTray = TglMinimizeToTray.IsChecked == true;
        profile.CloseToTray = TglCloseToTray.IsChecked == true;
        _settings.Save();
        SyncTrayVisibility();
        ToastText.Text = "Behavior saved.";
    }

    private void AutostartToggle_Changed(object sender, RoutedEventArgs e)
    {
        if (_isUpdatingUi) return;
        bool enable = TglAutostart.IsChecked == true;
        bool ok = AutostartService.SetEnabled(enable);
        ToastText.Text = ok
            ? (enable ? "Autostart enabled (starts minimized in tray)." : "Autostart disabled.")
            : "Could not update autostart entry.";
    }

    private void BtnDuplicateProfile_Click(object sender, RoutedEventArgs e)
    {
        var current = _settings.GetActiveProfile();
        string baseName = $"{current.Name} (Copy)";
        string name = baseName;
        int i = 2;
        while (_settings.Profiles.Any(p => string.Equals(p.Name, name, StringComparison.OrdinalIgnoreCase)))
            name = $"{baseName} {i++}";

        var copy = current.CloneWithName(name);
        _settings.Profiles.Add(copy);
        _settings.ActiveProfileName = copy.Name;
        _settings.Save();
        RefreshProfileListAndBindUi();
        ToastText.Text = $"Created profile \"{copy.Name}\".";
    }

    private void BtnRenameProfile_Click(object sender, RoutedEventArgs e)
    {
        TxtRenameProfile.Text = _settings.GetActiveProfile().Name;
        RenameBar.Visibility = Visibility.Visible;
        TxtRenameProfile.Focus();
        TxtRenameProfile.SelectAll();
    }

    private void BtnRenameConfirm_Click(object sender, RoutedEventArgs e)
    {
        string newName = TxtRenameProfile.Text.Trim();
        if (string.IsNullOrWhiteSpace(newName)) return;

        var current = _settings.GetActiveProfile();
        if (_settings.Profiles.Any(p => p != current && string.Equals(p.Name, newName, StringComparison.OrdinalIgnoreCase)))
        {
            ToastText.Text = "A profile with this name already exists.";
            return;
        }

        current.Name = newName;
        _settings.ActiveProfileName = newName;
        _settings.Save();
        RenameBar.Visibility = Visibility.Collapsed;
        RefreshProfileListAndBindUi();
        ToastText.Text = $"Renamed profile to \"{newName}\".";
    }

    private void BtnRenameCancel_Click(object sender, RoutedEventArgs e) => RenameBar.Visibility = Visibility.Collapsed;

    private void BtnDeleteProfile_Click(object sender, RoutedEventArgs e)
    {
        if (_settings.Profiles.Count <= 1) return;
        var current = _settings.GetActiveProfile();
        _settings.Profiles.Remove(current);
        _settings.ActiveProfileName = _settings.Profiles[0].Name;
        _settings.Save();
        RefreshProfileListAndBindUi();
        ToastText.Text = $"Deleted profile \"{current.Name}\".";
    }

    private void BtnExportProfile_Click(object sender, RoutedEventArgs e)
    {
        var current = _settings.GetActiveProfile();
        var dlg = new SaveFileDialog
        {
            Title = "Export Profile",
            Filter = "JSON Profile (*.json)|*.json",
            FileName = $"{current.Name.Replace(' ', '_')}.json"
        };
        if (dlg.ShowDialog() == true)
        {
            AppSettings.ExportProfile(current, dlg.FileName);
            ToastText.Text = $"Exported profile: {System.IO.Path.GetFileName(dlg.FileName)}";
        }
    }

    private void BtnImportProfile_Click(object sender, RoutedEventArgs e)
    {
        var dlg = new OpenFileDialog
        {
            Title = "Import Profile",
            Filter = "JSON Profile (*.json)|*.json"
        };
        if (dlg.ShowDialog() == true)
        {
            try
            {
                var imported = AppSettings.ImportProfile(dlg.FileName);
                if (imported == null || string.IsNullOrWhiteSpace(imported.Name))
                {
                    ToastText.Text = "Invalid profile file.";
                    return;
                }
                imported.EnsureAllModes();
                string name = imported.Name;
                int i = 2;
                while (_settings.Profiles.Any(p => string.Equals(p.Name, name, StringComparison.OrdinalIgnoreCase)))
                    name = $"{imported.Name} ({i++})";
                imported.Name = name;

                _settings.Profiles.Add(imported);
                _settings.ActiveProfileName = imported.Name;
                _settings.Save();
                RefreshProfileListAndBindUi();
                ToastText.Text = $"Imported profile \"{imported.Name}\".";
            }
            catch (Exception ex)
            {
                ToastText.Text = $"Import error: {ex.Message}";
            }
        }
    }

    private static void SelectChoice<T>(ComboBox box, T value)
    {
        if (box.ItemsSource is IEnumerable<ChoiceItem<T>> items)
        {
            var match = items.FirstOrDefault(x => EqualityComparer<T>.Default.Equals(x.Value, value));
            if (match != null) box.SelectedItem = match;
        }
    }

    private async void BtnScan_Click(object sender, RoutedEventArgs e)
    {
        BtnScan.IsEnabled = false;
        ToastText.Text = "Scanning system...";

        try
        {
            var results = await SystemScannerService.ScanSystemAsync();
            _scanItems ??= new ObservableCollection<ScanItem>();
            ScanGrid.ItemsSource = _scanItems;
            _scanItems.Clear();
            foreach (var item in results)
                _scanItems.Add(item);

            int openCount = results.Count(i => !i.IsAlreadyBlocked);
            ToastText.Text = $"Scan complete: {results.Count} items ({openCount} active).";
            AppendLog($"[Scan] Found {results.Count} items ({openCount} active).");
        }
        catch (Exception ex)
        {
            ToastText.Text = $"Scan error: {ex.Message}";
            AppendLog($"[Scan Error] {ex.Message}");
        }
        finally
        {
            BtnScan.IsEnabled = true;
        }
    }

    private async void BtnBlockSelected_Click(object sender, RoutedEventArgs e)
    {
        if (_scanItems == null) return;
        var selected = _scanItems.Where(i => i.Selected && !i.IsAlreadyBlocked).ToList();
        if (selected.Count == 0)
        {
            ToastText.Text = "No active items selected.";
            return;
        }

        BtnBlockSelected.IsEnabled = false;
        ToastText.Text = "Backing up & blocking (UAC)...";
        var (ok, msg) = await SystemScannerService.BlockSelectedWithBackupAsync(selected);
        AppendLog($"[Block] {msg}");
        ToastText.Text = msg;
        BtnBlockSelected.IsEnabled = true;

        if (ok) BtnScan_Click(this, new RoutedEventArgs());
    }

    private async void BtnRollback_Click(object sender, RoutedEventArgs e)
    {
        BtnRollback.IsEnabled = false;
        ToastText.Text = "Running rollback (UAC)...";
        var (ok, msg) = await SystemScannerService.RunRollbackAsync();
        AppendLog($"[Rollback] {msg}");
        ToastText.Text = msg;
        BtnRollback.IsEnabled = true;

        if (ok && _scanItems != null) BtnScan_Click(this, new RoutedEventArgs());
    }

    private void AppendLog(string message)
    {
        string line = $"[{DateTime.Now:HH:mm:ss}] {message}";
        if (LogBox.Text.Length > 0)
            LogBox.AppendText(Environment.NewLine);
        LogBox.AppendText(line);
        LogBox.ScrollToEnd();
    }
}
