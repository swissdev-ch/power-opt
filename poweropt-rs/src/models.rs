use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum PowerModeId {
    None = 0,
    Eco = 1,
    Balanced60 = 2,
    Performance = 3,
    Entertainment = 4,
}

impl Default for PowerModeId {
    fn default() -> Self {
        Self::None
    }
}

impl PowerModeId {
    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Off (Windows Default)",
            Self::Eco => "Eco Mode",
            Self::Entertainment => "Entertainment",
            Self::Balanced60 => "Balanced",
            Self::Performance => "Performance",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum PowerPlanOption {
    Unchanged = 0,
    PowerSaver = 1,
    Balanced = 2,
    BestPerformance = 3,
}

impl Default for PowerPlanOption {
    fn default() -> Self {
        Self::Unchanged
    }
}

impl PowerPlanOption {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Unchanged",
            Self::PowerSaver => "Power Saver (Best Efficiency)",
            Self::Balanced => "Balanced",
            Self::BestPerformance => "Best Performance / High Perf",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum BatterySaverOption {
    Unchanged = 0,
    EnableAlways = 1,
    Default20 = 2,
    DisableAlways = 3,
}

impl Default for BatterySaverOption {
    fn default() -> Self {
        Self::Unchanged
    }
}

impl BatterySaverOption {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Unchanged",
            Self::EnableAlways => "Enable (100% on battery)",
            Self::Default20 => "Windows Default (20%)",
            Self::DisableAlways => "Disable (0%)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum CpuBoostOption {
    Unchanged = 0,
    Disable = 1,
    Enable = 2,
}

impl Default for CpuBoostOption {
    fn default() -> Self {
        Self::Unchanged
    }
}

impl CpuBoostOption {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Unchanged",
            Self::Disable => "Disable (quiet & efficient)",
            Self::Enable => "Enable (Windows default)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum TransparencyOption {
    Unchanged = 0,
    Disable = 1,
    Restore = 2,
}

impl Default for TransparencyOption {
    fn default() -> Self {
        Self::Unchanged
    }
}

impl TransparencyOption {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Unchanged",
            Self::Disable => "Disable (reduces GPU/DWM load)",
            Self::Restore => "Restore original setting",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(u8)]
pub enum HdrOption {
    Unchanged = 0,
    Enable = 1,
    Disable = 2,
}

impl Default for HdrOption {
    fn default() -> Self {
        Self::Unchanged
    }
}

impl HdrOption {
    pub fn label(self) -> &'static str {
        match self {
            Self::Unchanged => "Unchanged",
            Self::Enable => "Enable (HDR On)",
            Self::Disable => "Disable (SDR)",
        }
    }
}

fn default_brightness() -> i32 {
    -1
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ModeConfig {
    #[serde(default)]
    pub target_refresh_rate_hz: i32,
    #[serde(default)]
    pub hdr: HdrOption,
    #[serde(default)]
    pub power_plan: PowerPlanOption,
    #[serde(default)]
    pub battery_saver: BatterySaverOption,
    #[serde(default)]
    pub cpu_boost: CpuBoostOption,
    #[serde(default)]
    pub max_cpu_state_percent: i32,
    #[serde(default)]
    pub transparency: TransparencyOption,
    #[serde(default = "default_brightness")]
    pub brightness_percent: i32,
}

impl Default for ModeConfig {
    fn default() -> Self {
        Self {
            target_refresh_rate_hz: 0,
            hdr: HdrOption::Unchanged,
            power_plan: PowerPlanOption::Unchanged,
            battery_saver: BatterySaverOption::Unchanged,
            cpu_boost: CpuBoostOption::Unchanged,
            max_cpu_state_percent: 0,
            transparency: TransparencyOption::Unchanged,
            brightness_percent: -1,
        }
    }
}

impl ModeConfig {
    pub fn build_summary(&self) -> String {
        let mut parts: Vec<String> = Vec::with_capacity(6);
        if self.target_refresh_rate_hz > 0 {
            parts.push(format!("{} Hz", self.target_refresh_rate_hz));
        } else {
            parts.push("Hz unchanged".into());
        }
        match self.hdr {
            HdrOption::Enable => parts.push("HDR on".into()),
            HdrOption::Disable => parts.push("HDR off".into()),
            HdrOption::Unchanged => {}
        }
        parts.push(
            match self.power_plan {
                PowerPlanOption::PowerSaver => "Power Saver",
                PowerPlanOption::Balanced => "Balanced",
                PowerPlanOption::BestPerformance => "Best Performance",
                PowerPlanOption::Unchanged => "Plan unchanged",
            }
            .into(),
        );
        match self.battery_saver {
            BatterySaverOption::EnableAlways => parts.push("Battery Saver on".into()),
            BatterySaverOption::DisableAlways => parts.push("Battery Saver off".into()),
            _ => {}
        }
        if self.cpu_boost == CpuBoostOption::Disable {
            parts.push("Boost off".into());
        }
        if self.max_cpu_state_percent > 0 && self.max_cpu_state_percent < 100 {
            parts.push(format!("CPU {}%", self.max_cpu_state_percent));
        }
        if self.brightness_percent >= 0 {
            parts.push(format!("Bright {}%", self.brightness_percent));
        }
        parts.join(" · ")
    }
}

fn default_minimize_to_tray() -> bool {
    true
}

fn default_eco() -> ModeConfig {
    UserProfile::default_eco_mode()
}

fn default_entertainment() -> ModeConfig {
    UserProfile::default_entertainment_mode()
}

fn default_balanced() -> ModeConfig {
    UserProfile::default_balanced_mode()
}

fn default_performance() -> ModeConfig {
    UserProfile::default_performance_mode()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct UserProfile {
    pub name: String,
    #[serde(default = "default_eco")]
    pub eco: ModeConfig,
    #[serde(default = "default_entertainment")]
    pub entertainment: ModeConfig,
    #[serde(default = "default_balanced")]
    pub balanced60: ModeConfig,
    #[serde(default = "default_performance")]
    pub performance: ModeConfig,
    #[serde(default)]
    pub auto_on_unplug: PowerModeId,
    #[serde(default)]
    pub auto_on_plug: PowerModeId,
    #[serde(default = "default_minimize_to_tray")]
    pub minimize_to_tray: bool,
    #[serde(default)]
    pub close_to_tray: bool,
}

impl UserProfile {
    pub fn default_eco_mode() -> ModeConfig {
        ModeConfig {
            target_refresh_rate_hz: 60,
            hdr: HdrOption::Disable,
            power_plan: PowerPlanOption::PowerSaver,
            battery_saver: BatterySaverOption::EnableAlways,
            cpu_boost: CpuBoostOption::Disable,
            max_cpu_state_percent: 70,
            transparency: TransparencyOption::Disable,
            brightness_percent: -1,
        }
    }

    pub fn default_entertainment_mode() -> ModeConfig {
        ModeConfig {
            target_refresh_rate_hz: 60,
            hdr: HdrOption::Enable,
            power_plan: PowerPlanOption::PowerSaver,
            battery_saver: BatterySaverOption::Default20,
            cpu_boost: CpuBoostOption::Disable,
            max_cpu_state_percent: 70,
            transparency: TransparencyOption::Disable,
            brightness_percent: -1,
        }
    }

    pub fn default_balanced_mode() -> ModeConfig {
        ModeConfig {
            target_refresh_rate_hz: 60,
            hdr: HdrOption::Unchanged,
            power_plan: PowerPlanOption::Balanced,
            battery_saver: BatterySaverOption::Default20,
            cpu_boost: CpuBoostOption::Enable,
            max_cpu_state_percent: 100,
            transparency: TransparencyOption::Restore,
            brightness_percent: -1,
        }
    }

    pub fn default_performance_mode() -> ModeConfig {
        ModeConfig {
            target_refresh_rate_hz: 120,
            hdr: HdrOption::Unchanged,
            power_plan: PowerPlanOption::BestPerformance,
            battery_saver: BatterySaverOption::DisableAlways,
            cpu_boost: CpuBoostOption::Enable,
            max_cpu_state_percent: 100,
            transparency: TransparencyOption::Restore,
            brightness_percent: -1,
        }
    }

    pub fn preset_neutral() -> Self {
        Self {
            name: "Default (Neutral)".into(),
            eco: Self::default_eco_mode(),
            entertainment: Self::default_entertainment_mode(),
            balanced60: Self::default_balanced_mode(),
            performance: Self::default_performance_mode(),
            auto_on_unplug: PowerModeId::None,
            auto_on_plug: PowerModeId::None,
            minimize_to_tray: true,
            close_to_tray: false,
        }
    }

    pub fn preset_max_battery() -> Self {
        let mut p = Self::preset_neutral();
        p.name = "Max Battery".into();
        p.auto_on_unplug = PowerModeId::Eco;
        p.auto_on_plug = PowerModeId::Balanced60;
        p
    }

    pub fn preset_gaming_docked() -> Self {
        let mut p = Self::preset_neutral();
        p.name = "Gaming / Docked".into();
        p.auto_on_unplug = PowerModeId::Balanced60;
        p.auto_on_plug = PowerModeId::Performance;
        p
    }

    pub fn mode_config(&self, mode: PowerModeId) -> &ModeConfig {
        match mode {
            PowerModeId::Eco => &self.eco,
            PowerModeId::Entertainment => &self.entertainment,
            PowerModeId::Balanced60 => &self.balanced60,
            PowerModeId::Performance => &self.performance,
            PowerModeId::None => &self.balanced60,
        }
    }

    pub fn mode_config_mut(&mut self, mode: PowerModeId) -> &mut ModeConfig {
        match mode {
            PowerModeId::Eco => &mut self.eco,
            PowerModeId::Entertainment => &mut self.entertainment,
            PowerModeId::Balanced60 => &mut self.balanced60,
            PowerModeId::Performance => &mut self.performance,
            PowerModeId::None => &mut self.balanced60,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppSettings {
    #[serde(default = "default_schema")]
    pub schema_version: u32,
    #[serde(default)]
    pub active_profile_name: String,
    #[serde(default)]
    pub active_mode: PowerModeId,
    #[serde(default)]
    pub saved_transparency_value: Option<u32>,
    #[serde(default)]
    pub smart_dock_charge_hold: bool,
    #[serde(default = "default_charge_limit")]
    pub smart_dock_charge_limit_percent: u8,
    #[serde(default)]
    pub profiles: Vec<UserProfile>,
}

fn default_schema() -> u32 {
    2
}

fn default_charge_limit() -> u8 {
    80
}

impl AppSettings {
    pub fn settings_path() -> PathBuf {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(base).join("PowerOptimisation").join("settings.json")
    }

    pub fn load() -> Self {
        let path = Self::settings_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&raw) {
                if !parsed.profiles.is_empty() {
                    parsed.ensure_valid();
                    return parsed;
                }
            }
            // Fallback: migrate legacy integer-enum settings if needed
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                let migrated = Self::migrate_json(&val);
                migrated.save();
                return migrated;
            }
        }
        let mut fresh = Self {
            schema_version: 2,
            active_profile_name: "Default (Neutral)".into(),
            active_mode: PowerModeId::None,
            saved_transparency_value: None,
            smart_dock_charge_hold: false,
            smart_dock_charge_limit_percent: 80,
            profiles: vec![
                UserProfile::preset_neutral(),
                UserProfile::preset_max_battery(),
                UserProfile::preset_gaming_docked(),
            ],
        };
        fresh.ensure_valid();
        fresh
    }

    fn migrate_json(val: &serde_json::Value) -> Self {
        let mut my = UserProfile::preset_neutral();
        my.name = "My Profile".into();

        // Handle legacy v1.1 C# integer-enum Profiles array
        if let Some(arr) = val.get("Profiles").and_then(|v| v.as_array()) {
            let active_name = val
                .get("ActiveProfileName")
                .and_then(|v| v.as_str())
                .unwrap_or("My Profile");
            let found = arr
                .iter()
                .find(|p| p.get("Name").and_then(|n| n.as_str()) == Some(active_name))
                .or_else(|| arr.first());
            if let Some(p) = found {
                if let Some(n) = p.get("Name").and_then(|v| v.as_str()) {
                    my.name = n.to_string();
                }
                let to_mode = |n: i64| match n {
                    1 => PowerModeId::Eco,
                    2 => PowerModeId::Balanced60,
                    3 => PowerModeId::Performance,
                    4 => PowerModeId::Entertainment,
                    _ => PowerModeId::None,
                };
                if let Some(n) = p.get("AutoOnUnplug").and_then(|v| v.as_i64()) {
                    my.auto_on_unplug = to_mode(n);
                }
                if let Some(n) = p.get("AutoOnPlug").and_then(|v| v.as_i64()) {
                    my.auto_on_plug = to_mode(n);
                }
                if let Some(b) = p.get("MinimizeToTray").and_then(|v| v.as_bool()) {
                    my.minimize_to_tray = b;
                }
                if let Some(b) = p.get("CloseToTray").and_then(|v| v.as_bool()) {
                    my.close_to_tray = b;
                }
            }
        } else {
            if val.get("AutoEcoOnUnplug").and_then(|v| v.as_bool()).unwrap_or(false) {
                my.auto_on_unplug = PowerModeId::Eco;
            }
            if val.get("AutoPowerOnPlug").and_then(|v| v.as_bool()).unwrap_or(false) {
                my.auto_on_plug = PowerModeId::Performance;
            }
        }

        let mut profiles = vec![my.clone()];
        for preset in [
            UserProfile::preset_neutral(),
            UserProfile::preset_max_battery(),
            UserProfile::preset_gaming_docked(),
        ] {
            if !profiles.iter().any(|x| x.name.eq_ignore_ascii_case(&preset.name)) {
                profiles.push(preset);
            }
        }
        let mut settings = Self {
            schema_version: 2,
            active_profile_name: my.name,
            active_mode: PowerModeId::None,
            saved_transparency_value: None,
            smart_dock_charge_hold: false,
            smart_dock_charge_limit_percent: 80,
            profiles,
        };
        settings.ensure_valid();
        settings
    }

    fn ensure_valid(&mut self) {
        if self.profiles.is_empty() {
            self.profiles = vec![
                UserProfile::preset_neutral(),
                UserProfile::preset_max_battery(),
                UserProfile::preset_gaming_docked(),
            ];
        }
        if !self.profiles.iter().any(|p| p.name.eq_ignore_ascii_case(&self.active_profile_name)) {
            self.active_profile_name = self.profiles[0].name.clone();
        }
        if !(50..=95).contains(&self.smart_dock_charge_limit_percent) {
            self.smart_dock_charge_limit_percent = 80;
        }
    }

    pub fn active_profile(&self) -> &UserProfile {
        self.profiles
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(&self.active_profile_name))
            .unwrap_or(&self.profiles[0])
    }

    pub fn active_profile_mut(&mut self) -> &mut UserProfile {
        let idx = self
            .profiles
            .iter()
            .position(|p| p.name.eq_ignore_ascii_case(&self.active_profile_name))
            .unwrap_or(0);
        &mut self.profiles[idx]
    }

    pub fn save(&self) {
        let path = Self::settings_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }

    pub fn export_profile(profile: &UserProfile, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(profile).map_err(|e| e.to_string())?;
        fs::write(path, json).map_err(|e| e.to_string())
    }

    pub fn import_profile(path: &Path) -> Result<UserProfile, String> {
        let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str::<UserProfile>(&raw).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backwards_compatible_settings_json_defaults_smart_dock_off_at_80() {
        let legacy_json = r#"{
            "SchemaVersion": 2,
            "ActiveProfileName": "Default (Neutral)",
            "ActiveMode": "Eco",
            "SavedTransparencyValue": null,
            "Profiles": [
                {
                    "Name": "Default (Neutral)",
                    "AutoOnUnplug": "None",
                    "AutoOnPlug": "None",
                    "MinimizeToTray": true,
                    "CloseToTray": false
                }
            ]
        }"#;
        let mut parsed: AppSettings = serde_json::from_str(legacy_json).expect("legacy JSON must parse");
        parsed.ensure_valid();
        assert!(!parsed.smart_dock_charge_hold);
        assert_eq!(parsed.smart_dock_charge_limit_percent, 80);
    }
}
