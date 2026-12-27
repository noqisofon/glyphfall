//! `glyphfall-core::world` を Bevy の `Resource` として使うための薄いラップ層。

use bevy::prelude::*;
use glyphfall_core::world::{EraPreset, StylePreset, WorldAxes, WorldSettings};

/// ゲーム中の世界設定。設定画面はまだ無いので、当面は既定値のまま使う。
#[derive(Resource)]
pub struct WorldSettingsRes(pub WorldSettings);

impl WorldSettingsRes {
    /// app の初期値: 時代 late_medieval（襲撃率10%＝遭遇率が従来と変わらない）、様式 historical_fantasy
    /// （2026-12-26 りひにー決定）。
    pub const DEFAULT_ERA: EraPreset = EraPreset::LateMedieval;
    pub const DEFAULT_STYLE: StylePreset = StylePreset::HistoricalFantasy;

    /// 世界全体の6軸の値。
    pub fn axes(&self) -> WorldAxes {
        self.0.resolve()
    }
}

impl Default for WorldSettingsRes {
    fn default() -> Self {
        Self(WorldSettings::new(Self::DEFAULT_ERA, Self::DEFAULT_STYLE))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_world_keeps_existing_encounter_rate() {
        let axes = WorldSettingsRes::default().axes();
        // 襲撃率10% → 治安倍率1.0、減衰5 → 基準の耐久度減衰
        assert_eq!(axes.raid_rate_per_day.get(), 10);
        assert_eq!(
            axes.carriage_wear_per_day,
            glyphfall_core::town::DEFAULT_CARRIAGE_WEAR_PER_DAY
        );
    }
}
