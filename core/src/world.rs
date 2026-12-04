//! ADR-0025 / ADR-0027（どちらも Proposed）: 世界観プリセットと差分保存
//!
//! 難易度を「どんな世界に生まれ落ちたか」として扱う。世界設定は
//! 「ベースプリセット＋上書き分（差分）」だけを持ち、実際の値は [`WorldSettings::resolve`] で求める。
//!
//! ここで扱うのは ADR-0025 の6軸のみ。ADR-0027 の `eraPreset` / `stylePreset`、JSON 保存形式、
//! 旅シミュレーションや突発イベントへの接続は未実装（PROGRESS.md の「詰まり」を参照）。

/// 0〜100 の百分率。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Percent(u8);

impl Percent {
    /// 100 を超える値は `None`。
    pub const fn new(value: u8) -> Option<Self> {
        if value <= 100 {
            Some(Self(value))
        } else {
            None
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

/// 1章あたりの期待発生回数。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EventsPerChapter(f32);

impl EventsPerChapter {
    /// 負の値・非有限値は `None`。
    pub fn new(value: f32) -> Option<Self> {
        (value.is_finite() && value >= 0.0).then_some(Self(value))
    }

    pub const fn get(self) -> f32 {
        self.0
    }
}

/// 情報開示レベル（ヒントの親切さ、0〜3）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum InfoDisclosure {
    /// 0: なし
    None,
    /// 1: 最小限
    Minimal,
    /// 2: 標準
    Standard,
    /// 3: 親切
    Kind,
}

impl InfoDisclosure {
    pub const fn level(self) -> u8 {
        self as u8
    }
}

/// ADR-0025 の6軸すべてが決まった状態の値。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldAxes {
    /// 識字率（住民の識字率）
    pub literacy_rate: Percent,
    /// 治安（旅程1日あたりの襲撃・盗難イベント発生率。高いほど危険）
    pub raid_rate_per_day: Percent,
    /// 馬車耐久度減衰（耐久度100スタート想定で、1日あたりの消費量）
    pub carriage_wear_per_day: u8,
    /// 情報開示レベル
    pub info_disclosure: InfoDisclosure,
    /// 苦難の乙女発生率
    pub damsel_events_per_chapter: EventsPerChapter,
    /// 仲間運指数（良質な仲間候補が出現する割合）
    pub companion_luck: Percent,
}

/// 6軸を一括で決めるベースプリセット。
///
/// 「V1.04幼馴染誘拐祭り版」「仲間運Very Hard版」はここには含めず、
/// 上書きの使用例として [`WorldSettings`] で表現する（ADR-0025 Decision 2）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldPreset {
    ProsperousCentral,
    LawlessFrontier,
    LiterateTheocracy,
}

impl WorldPreset {
    pub const ALL: [WorldPreset; 3] = [
        WorldPreset::ProsperousCentral,
        WorldPreset::LawlessFrontier,
        WorldPreset::LiterateTheocracy,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            WorldPreset::ProsperousCentral => "豊かな中央領",
            WorldPreset::LawlessFrontier => "辺境の無法地帯",
            WorldPreset::LiterateTheocracy => "識字ある神権都市",
        }
    }

    /// ADR-0025 の表に示された初期値。
    pub const fn axes(self) -> WorldAxes {
        match self {
            WorldPreset::ProsperousCentral => WorldAxes {
                literacy_rate: Percent(85),
                raid_rate_per_day: Percent(3),
                carriage_wear_per_day: 2,
                info_disclosure: InfoDisclosure::Kind,
                damsel_events_per_chapter: EventsPerChapter(0.3),
                companion_luck: Percent(60),
            },
            WorldPreset::LawlessFrontier => WorldAxes {
                literacy_rate: Percent(25),
                raid_rate_per_day: Percent(22),
                carriage_wear_per_day: 8,
                info_disclosure: InfoDisclosure::Minimal,
                damsel_events_per_chapter: EventsPerChapter(0.6),
                companion_luck: Percent(35),
            },
            WorldPreset::LiterateTheocracy => WorldAxes {
                literacy_rate: Percent(95),
                raid_rate_per_day: Percent(5),
                carriage_wear_per_day: 6,
                info_disclosure: InfoDisclosure::Standard,
                damsel_events_per_chapter: EventsPerChapter(0.2),
                companion_luck: Percent(15),
            },
        }
    }
}

/// プリセット（または上位階層）からの差分。`None` の軸は上位の値を継承する。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WorldOverrides {
    pub literacy_rate: Option<Percent>,
    pub raid_rate_per_day: Option<Percent>,
    pub carriage_wear_per_day: Option<u8>,
    pub info_disclosure: Option<InfoDisclosure>,
    pub damsel_events_per_chapter: Option<EventsPerChapter>,
    pub companion_luck: Option<Percent>,
}

impl WorldOverrides {
    /// `base` のうち、指定のある軸だけを置き換える。
    pub fn apply(&self, base: WorldAxes) -> WorldAxes {
        WorldAxes {
            literacy_rate: self.literacy_rate.unwrap_or(base.literacy_rate),
            raid_rate_per_day: self.raid_rate_per_day.unwrap_or(base.raid_rate_per_day),
            carriage_wear_per_day: self
                .carriage_wear_per_day
                .unwrap_or(base.carriage_wear_per_day),
            info_disclosure: self.info_disclosure.unwrap_or(base.info_disclosure),
            damsel_events_per_chapter: self
                .damsel_events_per_chapter
                .unwrap_or(base.damsel_events_per_chapter),
            companion_luck: self.companion_luck.unwrap_or(base.companion_luck),
        }
    }

    /// `values` のうち `base` と異なる軸だけを差分として取り出す。
    pub fn diff(base: WorldAxes, values: WorldAxes) -> Self {
        fn changed<T: PartialEq>(base: T, value: T) -> Option<T> {
            (base != value).then_some(value)
        }
        Self {
            literacy_rate: changed(base.literacy_rate, values.literacy_rate),
            raid_rate_per_day: changed(base.raid_rate_per_day, values.raid_rate_per_day),
            carriage_wear_per_day: changed(
                base.carriage_wear_per_day,
                values.carriage_wear_per_day,
            ),
            info_disclosure: changed(base.info_disclosure, values.info_disclosure),
            damsel_events_per_chapter: changed(
                base.damsel_events_per_chapter,
                values.damsel_events_per_chapter,
            ),
            companion_luck: changed(base.companion_luck, values.companion_luck),
        }
    }
}

/// 保存対象となる世界設定。ベースプリセットと差分だけを持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldSettings {
    pub preset: WorldPreset,
    pub overrides: WorldOverrides,
}

impl WorldSettings {
    /// 上書きなしのプリセットそのもの。
    pub fn from_preset(preset: WorldPreset) -> Self {
        Self {
            preset,
            overrides: WorldOverrides::default(),
        }
    }

    /// 全軸の値から、プリセットとの差分だけを持つ設定を作る（詳細設定画面の確定用）。
    pub fn from_axes(preset: WorldPreset, values: WorldAxes) -> Self {
        Self {
            preset,
            overrides: WorldOverrides::diff(preset.axes(), values),
        }
    }

    /// この世界全体の値。
    pub fn resolve(&self) -> WorldAxes {
        self.overrides.apply(self.preset.axes())
    }

    /// 「国 → 地域 → 町」の順に階層の差分を重ねた値（ADR-0027）。
    /// 下位に指定がない軸は上位の値を継承する。
    pub fn resolve_for(&self, layers: &[WorldOverrides]) -> WorldAxes {
        layers
            .iter()
            .fold(self.resolve(), |axes, layer| layer.apply(axes))
    }

    /// V1.04幼馴染誘拐祭り版: 中央領を土台に、苦難の乙女発生率だけを突出させる。
    pub fn damsel_festival_v104() -> Self {
        Self {
            preset: WorldPreset::ProsperousCentral,
            overrides: WorldOverrides {
                damsel_events_per_chapter: Some(EventsPerChapter(1.0)),
                ..WorldOverrides::default()
            },
        }
    }

    /// 仲間運Very Hard版: 辺境を土台に、仲間運指数だけを最低値にする。
    pub fn companion_luck_very_hard() -> Self {
        Self {
            preset: WorldPreset::LawlessFrontier,
            overrides: WorldOverrides {
                companion_luck: Some(Percent(5)),
                ..WorldOverrides::default()
            },
        }
    }

    /// 最初から選べる5種の世界（表示名と設定）。
    pub fn builtin() -> [(&'static str, WorldSettings); 5] {
        let base = |preset: WorldPreset| (preset.name(), Self::from_preset(preset));
        [
            base(WorldPreset::ProsperousCentral),
            base(WorldPreset::LawlessFrontier),
            base(WorldPreset::LiterateTheocracy),
            ("V1.04幼馴染誘拐祭り版", Self::damsel_festival_v104()),
            ("仲間運Very Hard版", Self::companion_luck_very_hard()),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn percent(value: u8) -> Percent {
        Percent::new(value).unwrap()
    }

    #[test]
    fn builtin_worlds_match_adr_table() {
        // 識字率, 治安, 耐久度減衰, 情報開示, 乙女発生率, 仲間運
        let expected = [
            ("豊かな中央領", 85, 3, 2, 3, 0.3, 60),
            ("辺境の無法地帯", 25, 22, 8, 1, 0.6, 35),
            ("識字ある神権都市", 95, 5, 6, 2, 0.2, 15),
            ("V1.04幼馴染誘拐祭り版", 85, 3, 2, 3, 1.0, 60),
            ("仲間運Very Hard版", 25, 22, 8, 1, 0.6, 5),
        ];
        for ((name, settings), row) in WorldSettings::builtin().into_iter().zip(expected) {
            let axes = settings.resolve();
            let actual = (
                name,
                axes.literacy_rate.get(),
                axes.raid_rate_per_day.get(),
                axes.carriage_wear_per_day,
                axes.info_disclosure.level(),
                axes.damsel_events_per_chapter.get(),
                axes.companion_luck.get(),
            );
            assert_eq!(actual, row);
        }
    }

    #[test]
    fn diff_keeps_only_changed_axes() {
        let preset = WorldPreset::LawlessFrontier;
        let mut values = preset.axes();
        values.literacy_rate = percent(70);

        let settings = WorldSettings::from_axes(preset, values);

        assert_eq!(
            settings.overrides,
            WorldOverrides {
                literacy_rate: Some(percent(70)),
                ..WorldOverrides::default()
            }
        );
        assert_eq!(settings.resolve(), values);
    }

    #[test]
    fn unchanged_values_produce_empty_diff() {
        for preset in WorldPreset::ALL {
            let settings = WorldSettings::from_axes(preset, preset.axes());
            assert_eq!(settings, WorldSettings::from_preset(preset));
        }
    }

    #[test]
    fn lower_layers_override_and_inherit() {
        let world = WorldSettings::from_preset(WorldPreset::ProsperousCentral);
        let country = WorldOverrides {
            literacy_rate: Some(percent(50)),
            raid_rate_per_day: Some(percent(10)),
            ..WorldOverrides::default()
        };
        let region = WorldOverrides::default();
        let town = WorldOverrides {
            raid_rate_per_day: Some(percent(40)),
            ..WorldOverrides::default()
        };

        let axes = world.resolve_for(&[country, region, town]);

        assert_eq!(axes.literacy_rate, percent(50));
        assert_eq!(axes.raid_rate_per_day, percent(40));
        assert_eq!(axes.companion_luck, percent(60));
    }

    #[test]
    fn out_of_range_values_are_rejected() {
        assert!(Percent::new(100).is_some());
        assert!(Percent::new(101).is_none());
        assert!(EventsPerChapter::new(-0.1).is_none());
        assert!(EventsPerChapter::new(f32::NAN).is_none());
    }
}
