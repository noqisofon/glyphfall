//! ADR-0027: 世界設定の JSON 保存（差分保存）。
//!
//! 2026-12-24 りひにー決定: 段階値で保存し、キー名は仕様書（`literacyRate` 等）に合わせる。
//! 保存するのは「時代・様式・名前付きプリセット・プレイヤーの詳細設定の差分」だけ。
//! 既定値テーブルの値そのものは保存しない（テーブルのバージョニングは未決）。
//!
//! 前方互換: `formatVersion` は必須。知らないキー・知らない値は無視して既定にフォールバックする。
//!
//! ```json
//! {
//!   "formatVersion": 1,
//!   "eraPreset": "high_medieval",
//!   "stylePreset": "historical_fantasy",
//!   "namedPreset": "lawless_frontier",
//!   "settings": { "literacyRate": "low", "security": "mid" }
//! }
//! ```
//!
//! キー名のうち `namedPreset`・`security` の値・`infrastructureDurability` の値（段階値キー）・
//! `infoDisclosure`・`companionLuck` は仕様書に対応がなく、仮に決めたもの。

use serde_json::{json, Map, Value};

use super::{
    DamselFrequency, EraPreset, Grade, InfoDisclosure, Percent, StylePreset, WorldOverrides,
    WorldPreset, WorldSettings, GRADE_TABLE,
};

/// 現在の保存形式のバージョン。
pub const FORMAT_VERSION: u64 = 1;

/// JSON の読み書きで起きるエラー。
#[derive(Debug, PartialEq, Eq)]
pub enum WorldJsonError {
    /// JSON として読めない、または最上位がオブジェクトでない。
    Parse(String),
    /// `formatVersion` がない。
    MissingFormatVersion,
    /// 知らない新しい `formatVersion`。
    UnsupportedFormatVersion(u64),
    /// 段階値の表にない数値は段階値として保存できない（項目名と値）。
    NotGradeValue(&'static str, u8),
}

impl std::fmt::Display for WorldJsonError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WorldJsonError::Parse(e) => write!(f, "JSON を読めません: {e}"),
            WorldJsonError::MissingFormatVersion => write!(f, "formatVersion がありません"),
            WorldJsonError::UnsupportedFormatVersion(v) => {
                write!(f, "未対応の formatVersion です: {v}")
            }
            WorldJsonError::NotGradeValue(name, v) => {
                write!(f, "{name} の値 {v} は段階値にありません")
            }
        }
    }
}

impl std::error::Error for WorldJsonError {}

/// 段階値のキー（JSON の値）。
pub const fn grade_key(grade: Grade) -> &'static str {
    match grade {
        Grade::VeryLow => "very_low",
        Grade::Low => "low",
        Grade::LowToMid => "low_to_mid",
        Grade::Mid => "mid",
        Grade::MidToHigh => "mid_to_high",
        Grade::High => "high",
    }
}

pub fn grade_from_key(key: &str) -> Option<Grade> {
    GRADE_TABLE
        .iter()
        .map(|row| row.0)
        .find(|grade| grade_key(*grade) == key)
}

/// 名前付きプリセットのキー（JSON の値）。
pub const fn preset_key(preset: WorldPreset) -> &'static str {
    match preset {
        WorldPreset::ProsperousCentral => "prosperous_central",
        WorldPreset::LawlessFrontier => "lawless_frontier",
        WorldPreset::LiterateTheocracy => "literate_theocracy",
        WorldPreset::DamselFestivalV104 => "damsel_festival_v104",
        WorldPreset::CompanionLuckVeryHard => "companion_luck_very_hard",
    }
}

pub fn preset_from_key(key: &str) -> Option<WorldPreset> {
    WorldPreset::ALL
        .into_iter()
        .find(|preset| preset_key(*preset) == key)
}

fn info_from_level(level: u64) -> Option<InfoDisclosure> {
    match level {
        0 => Some(InfoDisclosure::None),
        1 => Some(InfoDisclosure::Minimal),
        2 => Some(InfoDisclosure::Standard),
        3 => Some(InfoDisclosure::Kind),
        _ => None,
    }
}

fn grade_by(
    name: &'static str,
    value: Percent,
    column: impl Fn(&(Grade, u8, u8, u8)) -> u8,
) -> Result<&'static str, WorldJsonError> {
    GRADE_TABLE
        .iter()
        .find(|row| column(row) == value.get())
        .map(|row| grade_key(row.0))
        .ok_or(WorldJsonError::NotGradeValue(name, value.get()))
}

impl WorldSettings {
    /// 世界設定を JSON（差分形式）にする。詳細設定が段階値の表にない数値だと `Err`。
    pub fn to_json(&self) -> Result<Value, WorldJsonError> {
        let mut settings = Map::new();
        let o = &self.overrides;
        if let Some(v) = o.literacy_rate {
            settings.insert(
                "literacyRate".into(),
                json!(grade_by("識字率", v, |r| r.1)?),
            );
        }
        if let Some(v) = o.raid_rate_per_day {
            settings.insert("security".into(), json!(grade_by("治安", v, |r| r.2)?));
        }
        if let Some(v) = o.carriage_wear_per_day {
            let key = GRADE_TABLE
                .iter()
                .find(|row| row.3 == v)
                .map(|row| grade_key(row.0))
                .ok_or(WorldJsonError::NotGradeValue("耐久度", v))?;
            settings.insert("infrastructureDurability".into(), json!(key));
        }
        if let Some(v) = o.info_disclosure {
            settings.insert("infoDisclosure".into(), json!(v.level()));
        }
        if let Some(v) = o.companion_luck {
            settings.insert("companionLuck".into(), json!(v.get()));
        }

        if let Some(v) = self.damsel_override {
            settings.insert("damselEventFrequency".into(), json!(v.key()));
        }

        let mut root = Map::new();
        root.insert("formatVersion".into(), json!(FORMAT_VERSION));
        root.insert("eraPreset".into(), json!(self.era.key()));
        root.insert("stylePreset".into(), json!(self.style.key()));
        if let Some(preset) = self.preset {
            root.insert("namedPreset".into(), json!(preset_key(preset)));
        }
        if !settings.is_empty() {
            root.insert("settings".into(), Value::Object(settings));
        }
        Ok(Value::Object(root))
    }

    pub fn to_json_string(&self) -> Result<String, WorldJsonError> {
        let value = self.to_json()?;
        serde_json::to_string_pretty(&value).map_err(|e| WorldJsonError::Parse(e.to_string()))
    }

    /// JSON から世界設定を読む。知らないキー・値は無視し、時代・様式は既定にフォールバックする。
    pub fn from_json(value: &Value) -> Result<Self, WorldJsonError> {
        let root = value
            .as_object()
            .ok_or_else(|| WorldJsonError::Parse("最上位がオブジェクトではありません".into()))?;
        let version = root
            .get("formatVersion")
            .and_then(Value::as_u64)
            .ok_or(WorldJsonError::MissingFormatVersion)?;
        if version > FORMAT_VERSION {
            return Err(WorldJsonError::UnsupportedFormatVersion(version));
        }

        let era = root
            .get("eraPreset")
            .and_then(Value::as_str)
            .and_then(EraPreset::from_key)
            .unwrap_or(WorldSettings::DEFAULT_ERA);
        let style = root
            .get("stylePreset")
            .and_then(Value::as_str)
            .and_then(StylePreset::from_key)
            .unwrap_or(WorldSettings::DEFAULT_STYLE);
        let preset = root
            .get("namedPreset")
            .and_then(Value::as_str)
            .and_then(preset_from_key);

        let mut overrides = WorldOverrides::default();
        let mut damsel_override = None;
        if let Some(settings) = root.get("settings").and_then(Value::as_object) {
            let grade = |key: &str| {
                settings
                    .get(key)
                    .and_then(Value::as_str)
                    .and_then(grade_from_key)
            };
            overrides.literacy_rate = grade("literacyRate").map(Grade::literacy_rate);
            overrides.raid_rate_per_day = grade("security").map(Grade::raid_rate_per_day);
            overrides.carriage_wear_per_day =
                grade("infrastructureDurability").map(Grade::carriage_wear_per_day);
            overrides.info_disclosure = settings
                .get("infoDisclosure")
                .and_then(Value::as_u64)
                .and_then(info_from_level);
            overrides.companion_luck = settings
                .get("companionLuck")
                .and_then(Value::as_u64)
                .and_then(|v| u8::try_from(v).ok())
                .and_then(Percent::new);
            // 旧キー damselEventsPerChapter は読まない（damselEventFrequency に置き換え）
            damsel_override = settings
                .get("damselEventFrequency")
                .and_then(Value::as_str)
                .and_then(DamselFrequency::from_key);
        }

        Ok(Self {
            era,
            style,
            preset,
            overrides,
            damsel_override,
        })
    }

    pub fn from_json_str(text: &str) -> Result<Self, WorldJsonError> {
        let value: Value =
            serde_json::from_str(text).map_err(|e| WorldJsonError::Parse(e.to_string()))?;
        Self::from_json(&value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_keys_round_trip() {
        for row in GRADE_TABLE {
            assert_eq!(grade_from_key(grade_key(row.0)), Some(row.0));
        }
        assert_eq!(grade_from_key("???"), None);
    }

    #[test]
    fn preset_keys_round_trip() {
        for preset in WorldPreset::ALL {
            assert_eq!(preset_from_key(preset_key(preset)), Some(preset));
        }
    }

    #[test]
    fn default_world_saves_only_era_and_style() {
        let s = WorldSettings::new(EraPreset::HighMedieval, StylePreset::HistoricalFantasy);
        let v = s.to_json().unwrap();
        assert_eq!(
            v,
            json!({
                "formatVersion": 1,
                "eraPreset": "high_medieval",
                "stylePreset": "historical_fantasy"
            })
        );
    }

    #[test]
    fn round_trip_keeps_preset_and_overrides() {
        let mut s = WorldSettings::new(EraPreset::LateMedieval, StylePreset::Narrowpa)
            .with_preset(WorldPreset::LawlessFrontier);
        s.overrides.literacy_rate = Some(Grade::Low.literacy_rate());
        s.overrides.raid_rate_per_day = Some(Grade::MidToHigh.raid_rate_per_day());
        s.overrides.carriage_wear_per_day = Some(Grade::High.carriage_wear_per_day());
        s.overrides.info_disclosure = Some(InfoDisclosure::Kind);
        s.damsel_override = Some(DamselFrequency::High);
        s.overrides.companion_luck = Percent::new(5);

        let text = s.to_json_string().unwrap();
        assert!(text.contains("\"literacyRate\": \"low\""));
        assert!(text.contains("\"security\": \"mid_to_high\""));
        assert!(text.contains("\"damselEventFrequency\": \"high\""));
        let back = WorldSettings::from_json_str(&text).unwrap();
        assert_eq!(back, s);
        assert_eq!(back.resolve(), s.resolve());
    }

    #[test]
    fn builtin_worlds_round_trip() {
        for (_, world) in WorldSettings::builtin() {
            let back = WorldSettings::from_json(&world.to_json().unwrap()).unwrap();
            assert_eq!(back, world);
        }
    }

    #[test]
    fn old_damsel_key_is_ignored() {
        let s = WorldSettings::from_json(&json!({
            "formatVersion": 1,
            "settings": { "damselEventsPerChapter": 1.0, "damselEventFrequency": "always" }
        }))
        .unwrap();
        assert_eq!(s.damsel_override, None);
        assert_eq!(s.damsel_frequency(), DamselFrequency::Medium);
    }

    #[test]
    fn non_grade_value_cannot_be_saved() {
        let mut s = WorldSettings::new(EraPreset::HighMedieval, StylePreset::Narrowpa);
        s.overrides.raid_rate_per_day = Percent::new(22);
        assert_eq!(s.to_json(), Err(WorldJsonError::NotGradeValue("治安", 22)));
    }

    #[test]
    fn format_version_is_required_and_future_versions_rejected() {
        assert_eq!(
            WorldSettings::from_json(&json!({ "eraPreset": "renaissance" })),
            Err(WorldJsonError::MissingFormatVersion)
        );
        assert_eq!(
            WorldSettings::from_json(&json!({ "formatVersion": 2 })),
            Err(WorldJsonError::UnsupportedFormatVersion(2))
        );
        assert!(matches!(
            WorldSettings::from_json_str("[1]"),
            Err(WorldJsonError::Parse(_))
        ));
        assert!(matches!(
            WorldSettings::from_json_str("{"),
            Err(WorldJsonError::Parse(_))
        ));
    }

    #[test]
    fn unknown_keys_and_values_fall_back_to_defaults() {
        let s = WorldSettings::from_json(&json!({
            "formatVersion": 1,
            "eraPreset": "space_age",
            "worldName": "どこか",
            "namedPreset": "nothing",
            "settings": { "literacyRate": "ultra", "security": "mid", "newThing": 1 },
            "demihumans": { "presence": "few" }
        }))
        .unwrap();
        assert_eq!(s.era, WorldSettings::DEFAULT_ERA);
        assert_eq!(s.style, WorldSettings::DEFAULT_STYLE);
        assert_eq!(s.preset, None);
        assert_eq!(s.overrides.literacy_rate, None);
        assert_eq!(
            s.overrides.raid_rate_per_day,
            Some(Grade::Mid.raid_rate_per_day())
        );
    }
}
