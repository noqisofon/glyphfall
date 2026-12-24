//! ADR-0025 / ADR-0027（どちらも Proposed）: 世界観プリセットと差分保存
//!
//! 難易度を「どんな世界に生まれ落ちたか」として扱う。6軸の値は次の順に重ねて決まる
//! （2026-12-12 りひにー決定。上ほど下位、下ほど優先）:
//!
//! 1. [`BASELINE_AXES`]（どの時代・様式も指定しない項目の既定値）
//! 2. 時代 [`EraPreset`]（`eraPreset`）
//! 3. 様式 [`StylePreset`]（`stylePreset`）— 時代と同じ項目を持つ場合は様式が勝つ（仮ルール）
//! 4. 名前付きプリセット [`WorldPreset`]（ADR-0025 の5種。時代＋様式の上に置く上書き）
//! 5. プレイヤーの詳細設定（[`WorldSettings::overrides`]）
//! 6. 国 → 地域 → 町 の上書き（[`WorldSettings::resolve_for`]）
//!
//! 時代・様式の既定値は仕様書の段階値（低／中／低〜中 など）で書き、数値への対応は
//! [`GRADE_TABLE`] の1か所にまとめてある。**数値はすべて仮値**。
//!
//! JSON 保存は [`json`] モジュール。未実装: ゲーム本体（app）への接続、乙女発生率の独立項目化。
//! PROGRESS.md の「詰まり」を参照。

pub mod json;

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

/// 6軸の定義。軸を足すときはここに1行追加し、[`BASELINE_AXES`] に既定値を足す
/// （時代・様式・名前付きプリセットで値を変えたい場合はそれぞれの表にも足す）。
/// [`WorldAxes`]（全軸が決まった値）と [`WorldOverrides`]（差分）はここから生成される。
macro_rules! define_world_axes {
    ($( $(#[$doc:meta])* $field:ident : $ty:ty, )*) => {
        /// 6軸すべてが決まった状態の値。
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct WorldAxes {
            $( $(#[$doc])* pub $field: $ty, )*
        }

        /// 上位からの差分。`None` の軸は上位の値を継承する。
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct WorldOverrides {
            $( $(#[$doc])* pub $field: Option<$ty>, )*
        }

        impl WorldOverrides {
            /// `base` のうち、指定のある軸だけを置き換える。
            pub fn apply(&self, base: WorldAxes) -> WorldAxes {
                WorldAxes {
                    $( $field: self.$field.unwrap_or(base.$field), )*
                }
            }

            /// `values` のうち `base` と異なる軸だけを差分として取り出す。
            pub fn diff(base: WorldAxes, values: WorldAxes) -> Self {
                Self {
                    $( $field: (base.$field != values.$field).then_some(values.$field), )*
                }
            }

            /// `upper` の上に `self` を重ねた差分（両方に指定があれば `self` が勝つ）。
            pub fn over(self, upper: WorldOverrides) -> WorldOverrides {
                WorldOverrides {
                    $( $field: self.$field.or(upper.$field), )*
                }
            }

            /// 指定のある軸が1つもない。
            pub fn is_empty(&self) -> bool {
                true $( && self.$field.is_none() )*
            }
        }
    };
}

define_world_axes! {
    /// 識字率（住民の識字率）
    literacy_rate: Percent,
    /// 治安（旅程1日あたりの襲撃・盗難イベント発生率。高いほど危険）
    raid_rate_per_day: Percent,
    /// 馬車耐久度減衰（耐久度100スタート想定で、1日あたりの消費量）
    carriage_wear_per_day: u8,
    /// 情報開示レベル
    info_disclosure: InfoDisclosure,
    /// 苦難の乙女発生率（プリセット軸か独立項目かは未決。現状は時代・様式では変えない）
    damsel_events_per_chapter: EventsPerChapter,
    /// 仲間運指数（良質な仲間候補が出現する割合）
    companion_luck: Percent,
}

// ===================================================================
// 仮値テーブル（2026-12-12 時点。すべて仮値。値を調整するときはこの節だけを直す）
// ===================================================================

/// 仕様書の段階値。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grade {
    /// 極低／極めて高い（悪い側の極）
    VeryLow,
    /// 低
    Low,
    /// 低〜中
    LowToMid,
    /// 中
    Mid,
    /// 中〜高
    MidToHigh,
    /// 高
    High,
}

/// 段階値 → 数値の対応（仮値）。
///
/// 列: 段階, 識字率(%), 治安の段階に対応する襲撃率(%/日), 耐久度の減りやすさに対応する減衰(/日)。
/// 治安と耐久度は「段階が高い＝良い世界」の向きにそろえてある
/// （治安=高 → 襲撃率が低い、耐久度の減りにくさ=高 → 減衰が小さい）。
#[rustfmt::skip]
pub const GRADE_TABLE: [(Grade, u8, u8, u8); 6] = [
    //  段階              識字率 襲撃率 減衰
    (Grade::VeryLow,      5,    25,   10),
    (Grade::Low,         20,    20,    8),
    (Grade::LowToMid,    35,    14,    6),
    (Grade::Mid,         50,    10,    5),
    (Grade::MidToHigh,   70,     6,    3),
    (Grade::High,        85,     3,    2),
];

/// 時代・様式のどれも指定しない軸の既定値（仮値）。
pub const BASELINE_AXES: WorldAxes = WorldAxes {
    literacy_rate: Percent(50),
    raid_rate_per_day: Percent(10),
    carriage_wear_per_day: 5,
    info_disclosure: InfoDisclosure::Standard,
    damsel_events_per_chapter: EventsPerChapter(0.3),
    companion_luck: Percent(35),
};

/// 時代・様式の既定値を段階値で書いたもの。`None` は「この時代／様式では指定しない」。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GradedDefaults {
    pub literacy: Option<Grade>,
    pub security: Option<Grade>,
    /// 馬車・インフラの耐久度の減りにくさ（高いほど減りにくい）
    pub durability: Option<Grade>,
    /// `hiddenParameters` の既定を情報開示レベルに読み替えたもの（仮対応）
    pub info_disclosure: Option<InfoDisclosure>,
}

/// 時代の既定値（仕様書 1節の表から。段階の読み替えは仮）。
pub const fn era_defaults(era: EraPreset) -> GradedDefaults {
    match era {
        // 識字率=極低, 治安=低, 耐久度の減りやすさ=極めて高, hidden 寄り
        EraPreset::EarlyMedieval => GradedDefaults {
            literacy: Some(Grade::VeryLow),
            security: Some(Grade::Low),
            durability: Some(Grade::VeryLow),
            info_disclosure: Some(InfoDisclosure::Minimal),
        },
        // 識字率=低, 治安=低〜中, 減りやすさ=高, hidden 寄り
        EraPreset::HighMedieval => GradedDefaults {
            literacy: Some(Grade::Low),
            security: Some(Grade::LowToMid),
            durability: Some(Grade::Low),
            info_disclosure: Some(InfoDisclosure::Minimal),
        },
        // 識字率=中, 治安=中, 減りやすさ=中, hidden 寄り
        EraPreset::LateMedieval => GradedDefaults {
            literacy: Some(Grade::Mid),
            security: Some(Grade::Mid),
            durability: Some(Grade::Mid),
            info_disclosure: Some(InfoDisclosure::Minimal),
        },
        // 識字率=中〜高, 治安=中〜高, 減りやすさ=中, 一部 appraisable
        EraPreset::Renaissance => GradedDefaults {
            literacy: Some(Grade::MidToHigh),
            security: Some(Grade::MidToHigh),
            durability: Some(Grade::Mid),
            info_disclosure: Some(InfoDisclosure::Standard),
        },
    }
}

/// 様式の既定値（仕様書 2節から）。指定した項目は時代の値より優先する（仮ルール）。
pub const fn style_defaults(style: StylePreset) -> GradedDefaults {
    match style {
        // 識字率=高, 治安=高, 耐久度は減りにくい, visible 寄り
        StylePreset::Narrowpa => GradedDefaults {
            literacy: Some(Grade::High),
            security: Some(Grade::High),
            durability: Some(Grade::High),
            info_disclosure: Some(InfoDisclosure::Kind),
        },
        // 時代の既定値をそのまま踏襲（上書きなし）
        StylePreset::HistoricalFantasy => GradedDefaults {
            literacy: None,
            security: None,
            durability: None,
            info_disclosure: None,
        },
    }
}

// ===================================================================

impl Grade {
    fn row(self) -> (Grade, u8, u8, u8) {
        GRADE_TABLE
            .into_iter()
            .find(|row| row.0 == self)
            .expect("GRADE_TABLE に全段階がある")
    }

    pub fn literacy_rate(self) -> Percent {
        Percent(self.row().1)
    }

    pub fn raid_rate_per_day(self) -> Percent {
        Percent(self.row().2)
    }

    pub fn carriage_wear_per_day(self) -> u8 {
        self.row().3
    }
}

impl GradedDefaults {
    /// 段階値を数値の差分に変換する。
    pub fn to_overrides(self) -> WorldOverrides {
        WorldOverrides {
            literacy_rate: self.literacy.map(Grade::literacy_rate),
            raid_rate_per_day: self.security.map(Grade::raid_rate_per_day),
            carriage_wear_per_day: self.durability.map(Grade::carriage_wear_per_day),
            info_disclosure: self.info_disclosure,
            ..WorldOverrides::default()
        }
    }
}

/// 時代プリセット（`eraPreset`）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EraPreset {
    EarlyMedieval,
    HighMedieval,
    LateMedieval,
    Renaissance,
}

impl EraPreset {
    pub const ALL: [EraPreset; 4] = [
        EraPreset::EarlyMedieval,
        EraPreset::HighMedieval,
        EraPreset::LateMedieval,
        EraPreset::Renaissance,
    ];

    /// 仕様書の値（JSON の `eraPreset`）。
    pub const fn key(self) -> &'static str {
        match self {
            EraPreset::EarlyMedieval => "early_medieval",
            EraPreset::HighMedieval => "high_medieval",
            EraPreset::LateMedieval => "late_medieval",
            EraPreset::Renaissance => "renaissance",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            EraPreset::EarlyMedieval => "中世前期",
            EraPreset::HighMedieval => "中世盛期",
            EraPreset::LateMedieval => "中世後期",
            EraPreset::Renaissance => "ルネサンス期",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|era| era.key() == key)
    }

    pub fn overrides(self) -> WorldOverrides {
        era_defaults(self).to_overrides()
    }
}

/// 様式プリセット（`stylePreset`）。時代とは独立に任意の組み合わせが可能。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StylePreset {
    /// ナーロッパ（なろう系お約束）
    Narrowpa,
    /// イバラギーッパ（仮称。史実寄りの折衷）
    HistoricalFantasy,
}

impl StylePreset {
    pub const ALL: [StylePreset; 2] = [StylePreset::Narrowpa, StylePreset::HistoricalFantasy];

    /// 仕様書の値（JSON の `stylePreset`）。
    pub const fn key(self) -> &'static str {
        match self {
            StylePreset::Narrowpa => "narrowpa",
            StylePreset::HistoricalFantasy => "historical_fantasy",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            StylePreset::Narrowpa => "ナーロッパ",
            StylePreset::HistoricalFantasy => "イバラギーッパ",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.key() == key)
    }

    pub fn overrides(self) -> WorldOverrides {
        style_defaults(self).to_overrides()
    }
}

/// 時代＋様式から決まる6軸（名前付きプリセット・詳細設定を重ねる前）。
pub fn era_style_axes(era: EraPreset, style: StylePreset) -> WorldAxes {
    style.overrides().over(era.overrides()).apply(BASELINE_AXES)
}

/// ADR-0025 の名前付きプリセット。時代＋様式の上に重ねる上書き。
///
/// 基準3種は ADR-0025 の表の6軸すべてを上書きする（＝選ぶと時代・様式による6軸の差は消える。
/// 時代・様式は6軸以外の項目にだけ効く）。部分上書きにするかは未決。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldPreset {
    ProsperousCentral,
    LawlessFrontier,
    LiterateTheocracy,
    /// 中央領を土台に、苦難の乙女発生率だけを突出させる
    DamselFestivalV104,
    /// 辺境を土台に、仲間運指数だけを最低値にする
    CompanionLuckVeryHard,
}

impl WorldPreset {
    pub const ALL: [WorldPreset; 5] = [
        WorldPreset::ProsperousCentral,
        WorldPreset::LawlessFrontier,
        WorldPreset::LiterateTheocracy,
        WorldPreset::DamselFestivalV104,
        WorldPreset::CompanionLuckVeryHard,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            WorldPreset::ProsperousCentral => "豊かな中央領",
            WorldPreset::LawlessFrontier => "辺境の無法地帯",
            WorldPreset::LiterateTheocracy => "識字ある神権都市",
            WorldPreset::DamselFestivalV104 => "V1.04幼馴染誘拐祭り版",
            WorldPreset::CompanionLuckVeryHard => "仲間運Very Hard版",
        }
    }

    /// ADR-0025 の表の値。
    pub fn overrides(self) -> WorldOverrides {
        fn all(
            literacy: u8,
            raid: u8,
            wear: u8,
            info: InfoDisclosure,
            damsel: f32,
            luck: u8,
        ) -> WorldOverrides {
            WorldOverrides {
                literacy_rate: Some(Percent(literacy)),
                raid_rate_per_day: Some(Percent(raid)),
                carriage_wear_per_day: Some(wear),
                info_disclosure: Some(info),
                damsel_events_per_chapter: Some(EventsPerChapter(damsel)),
                companion_luck: Some(Percent(luck)),
            }
        }
        match self {
            WorldPreset::ProsperousCentral => all(85, 3, 2, InfoDisclosure::Kind, 0.3, 60),
            WorldPreset::LawlessFrontier => all(25, 22, 8, InfoDisclosure::Minimal, 0.6, 35),
            WorldPreset::LiterateTheocracy => all(95, 5, 6, InfoDisclosure::Standard, 0.2, 15),
            WorldPreset::DamselFestivalV104 => WorldOverrides {
                damsel_events_per_chapter: Some(EventsPerChapter(1.0)),
                ..WorldOverrides::default()
            }
            .over(WorldPreset::ProsperousCentral.overrides()),
            WorldPreset::CompanionLuckVeryHard => WorldOverrides {
                companion_luck: Some(Percent(5)),
                ..WorldOverrides::default()
            }
            .over(WorldPreset::LawlessFrontier.overrides()),
        }
    }
}

/// 保存対象となる世界設定。時代・様式・名前付きプリセットと、プレイヤーの差分だけを持つ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldSettings {
    pub era: EraPreset,
    pub style: StylePreset,
    /// 名前付きプリセット（なしなら時代＋様式の値そのまま）
    pub preset: Option<WorldPreset>,
    /// プレイヤーの詳細設定（プリセットまでの値からの差分）
    pub overrides: WorldOverrides,
}

impl WorldSettings {
    /// 時代・様式を指定しないときの既定（仕様書 7節の例に合わせた仮の既定）。
    pub const DEFAULT_ERA: EraPreset = EraPreset::HighMedieval;
    pub const DEFAULT_STYLE: StylePreset = StylePreset::HistoricalFantasy;

    /// 時代＋様式だけの世界。
    pub fn new(era: EraPreset, style: StylePreset) -> Self {
        Self {
            era,
            style,
            preset: None,
            overrides: WorldOverrides::default(),
        }
    }

    /// 既定の時代・様式に名前付きプリセットを重ねた世界。
    pub fn from_preset(preset: WorldPreset) -> Self {
        Self::new(Self::DEFAULT_ERA, Self::DEFAULT_STYLE).with_preset(preset)
    }

    pub fn with_preset(mut self, preset: WorldPreset) -> Self {
        self.preset = Some(preset);
        self
    }

    /// プレイヤーの詳細設定を重ねる前の値（時代 → 様式 → 名前付きプリセット）。
    pub fn base(&self) -> WorldAxes {
        let axes = era_style_axes(self.era, self.style);
        match self.preset {
            Some(preset) => preset.overrides().apply(axes),
            None => axes,
        }
    }

    /// 全軸の値から、[`Self::base`] との差分だけを詳細設定として持つ（詳細設定画面の確定用）。
    pub fn with_axes(mut self, values: WorldAxes) -> Self {
        self.overrides = WorldOverrides::diff(self.base(), values);
        self
    }

    /// この世界全体の値。
    pub fn resolve(&self) -> WorldAxes {
        self.overrides.apply(self.base())
    }

    /// 「国 → 地域 → 町」の順に階層の差分を重ねた値（ADR-0027）。
    /// 下位に指定がない軸は上位の値を継承する。
    pub fn resolve_for(&self, layers: &[WorldOverrides]) -> WorldAxes {
        layers
            .iter()
            .fold(self.resolve(), |axes, layer| layer.apply(axes))
    }

    /// 最初から選べる5種の世界（表示名と設定）。
    pub fn builtin() -> [(&'static str, WorldSettings); 5] {
        WorldPreset::ALL.map(|preset| (preset.name(), Self::from_preset(preset)))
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
        let world = WorldSettings::from_preset(WorldPreset::LawlessFrontier);
        let mut values = world.base();
        values.literacy_rate = percent(70);

        let settings = world.with_axes(values);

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
        for era in EraPreset::ALL {
            for style in StylePreset::ALL {
                let world = WorldSettings::new(era, style);
                assert!(world.with_axes(world.base()).overrides.is_empty());
                for preset in WorldPreset::ALL {
                    let world = world.with_preset(preset);
                    assert!(world.with_axes(world.base()).overrides.is_empty());
                }
            }
        }
    }

    #[test]
    fn era_and_style_combine_freely() {
        // 時代が進むほど識字率・治安が良くなる
        let literacy: Vec<u8> = EraPreset::ALL
            .iter()
            .map(|&era| {
                era_style_axes(era, StylePreset::HistoricalFantasy)
                    .literacy_rate
                    .get()
            })
            .collect();
        assert!(literacy.windows(2).all(|w| w[0] <= w[1]), "{literacy:?}");

        // historical_fantasy は時代の値をそのまま踏襲する
        for era in EraPreset::ALL {
            let axes = era_style_axes(era, StylePreset::HistoricalFantasy);
            assert_eq!(axes, era.overrides().apply(BASELINE_AXES));
        }

        // 様式が同じ項目を持てば様式が勝つ（仮ルール）
        let late = era_style_axes(EraPreset::LateMedieval, StylePreset::Narrowpa);
        let renaissance = era_style_axes(EraPreset::Renaissance, StylePreset::Narrowpa);
        assert_eq!(late.literacy_rate, Grade::High.literacy_rate());
        assert_eq!(late, renaissance);
        assert_eq!(late.info_disclosure, InfoDisclosure::Kind);

        // 時代・様式の表に無い軸は基準値のまま
        assert_eq!(late.companion_luck, BASELINE_AXES.companion_luck);
        assert_eq!(
            late.damsel_events_per_chapter,
            BASELINE_AXES.damsel_events_per_chapter
        );
    }

    #[test]
    fn named_preset_overrides_era_and_style() {
        let early = WorldSettings::new(EraPreset::EarlyMedieval, StylePreset::HistoricalFantasy);
        assert_eq!(
            early.resolve().literacy_rate,
            Grade::VeryLow.literacy_rate()
        );

        let festival = early.with_preset(WorldPreset::DamselFestivalV104);
        assert_eq!(festival.resolve().literacy_rate, percent(85));
        assert_eq!(
            festival.resolve().damsel_events_per_chapter,
            EventsPerChapter::new(1.0).unwrap()
        );

        // プレイヤーの詳細設定は名前付きプリセットより優先
        let custom = festival.with_axes(WorldAxes {
            literacy_rate: percent(40),
            ..festival.base()
        });
        assert_eq!(custom.resolve().literacy_rate, percent(40));
        assert_eq!(custom.base().literacy_rate, percent(85));
    }

    #[test]
    fn preset_keys_round_trip() {
        for era in EraPreset::ALL {
            assert_eq!(EraPreset::from_key(era.key()), Some(era));
        }
        for style in StylePreset::ALL {
            assert_eq!(StylePreset::from_key(style.key()), Some(style));
        }
        assert_eq!(EraPreset::from_key("modern"), None);
    }

    #[test]
    fn grade_table_covers_every_grade_once() {
        for grade in [
            Grade::VeryLow,
            Grade::Low,
            Grade::LowToMid,
            Grade::Mid,
            Grade::MidToHigh,
            Grade::High,
        ] {
            assert_eq!(GRADE_TABLE.iter().filter(|row| row.0 == grade).count(), 1);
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
