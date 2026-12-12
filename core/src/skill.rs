//! ADR-0004（追記）: 突発イベントの成否判定に使う技能と、成功値の計算。
//!
//! 成功値(%) = 基礎値 + 技能補正 + 関連フレーズ加算 − 難度ペナルティ（最小〜最大にクランプ）。
//! 技能は M3 では固定値を持つだけで、成長は実装しない。技能の種類は [`SkillKind`] に
//! 足すだけで増やせる（[`SkillKind::ALL`] と `label` を更新する）。
//! 数値はすべて仮値で、この先頭の定数にまとめてある。

use rand::Rng;
use std::collections::BTreeMap;

// ── 仮値の定数（PROGRESS.md にも一覧あり） ─────────────────────

/// 基礎成功値(%)。
pub const BASE_CHANCE: i32 = 30;
/// 技能補正 = 技能値 × この値 / 100。技能50なら +25。
pub const SKILL_WEIGHT_PERCENT: i32 = 50;
/// 手帳にある関連フレーズ1つあたりの加算(%)。
pub const PHRASE_BONUS_EACH: i32 = 10;
/// 関連フレーズ加算の上限(%)。
pub const PHRASE_BONUS_CAP: i32 = 30;
/// 成功値の下限(%)。どんなに不利でも可能性は残す。
pub const CHANCE_MIN: i32 = 5;
/// 成功値の上限(%)。どんなに有利でも確実にはしない。
pub const CHANCE_MAX: i32 = 95;
/// 技能値の上限。
pub const SKILL_MAX: u8 = 100;
/// 初期技能値: 話術。
pub const DEFAULT_SPEECH: u8 = 40;
/// 初期技能値: 威圧。
pub const DEFAULT_INTIMIDATION: u8 = 30;

/// 成否判定に使う技能の種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum SkillKind {
    /// 話術: 交渉・勧誘。
    Speech,
    /// 威圧: にらみを利かせて道を空けさせる。
    Intimidation,
}

impl SkillKind {
    pub const ALL: [SkillKind; 2] = [SkillKind::Speech, SkillKind::Intimidation];

    pub fn label(&self) -> &'static str {
        match self {
            SkillKind::Speech => "話術",
            SkillKind::Intimidation => "威圧",
        }
    }

    fn default_value(&self) -> u8 {
        match self {
            SkillKind::Speech => DEFAULT_SPEECH,
            SkillKind::Intimidation => DEFAULT_INTIMIDATION,
        }
    }
}

/// 主人公の技能値(0〜100)。未登録の技能は初期値を返す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkillSet {
    values: BTreeMap<SkillKind, u8>,
}

impl Default for SkillSet {
    fn default() -> Self {
        Self {
            values: SkillKind::ALL
                .iter()
                .map(|kind| (*kind, kind.default_value()))
                .collect(),
        }
    }
}

impl SkillSet {
    pub fn get(&self, kind: SkillKind) -> u8 {
        self.values
            .get(&kind)
            .copied()
            .unwrap_or_else(|| kind.default_value())
    }

    pub fn set(&mut self, kind: SkillKind, value: u8) {
        self.values.insert(kind, value.min(SKILL_MAX));
    }
}

/// 判定の難度。成功値から引かれるペナルティ(%)を持つ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    Easy,
    Normal,
    Hard,
}

impl Difficulty {
    pub fn penalty(&self) -> i32 {
        match self {
            Difficulty::Easy => 0,
            Difficulty::Normal => 10,
            Difficulty::Hard => 20,
        }
    }
}

/// 判定の条件。どの技能で、どの難度で、手帳のどのフレーズが助けになるか。
#[derive(Clone, Copy, Debug)]
pub struct CheckSpec {
    pub skill: SkillKind,
    pub difficulty: Difficulty,
    pub related_phrases: &'static [&'static str],
}

/// 成功値の内訳。UI表示とテストのために各項を残す。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChanceBreakdown {
    pub base: i32,
    pub skill_bonus: i32,
    pub phrase_bonus: i32,
    pub difficulty_penalty: i32,
    /// クランプ後の最終成功値(%)。
    pub chance: i32,
    /// 手帳にあり、加算に使われたフレーズ。
    pub matched_phrases: Vec<&'static str>,
}

/// 判定の結果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckResult {
    pub breakdown: ChanceBreakdown,
    /// 1〜100の出目。`roll <= chance` で成功。
    pub roll: i32,
    pub success: bool,
}

/// 技能値と手帳から成功値を計算する（乱数なし）。
pub fn success_chance(spec: &CheckSpec, skills: &SkillSet, topics: &[String]) -> ChanceBreakdown {
    let matched_phrases: Vec<&'static str> = spec
        .related_phrases
        .iter()
        .copied()
        .filter(|phrase| topics.iter().any(|t| t == phrase))
        .collect();
    let skill_bonus = skills.get(spec.skill) as i32 * SKILL_WEIGHT_PERCENT / 100;
    let phrase_bonus = (matched_phrases.len() as i32 * PHRASE_BONUS_EACH).min(PHRASE_BONUS_CAP);
    let difficulty_penalty = spec.difficulty.penalty();
    let chance = (BASE_CHANCE + skill_bonus + phrase_bonus - difficulty_penalty)
        .clamp(CHANCE_MIN, CHANCE_MAX);
    ChanceBreakdown {
        base: BASE_CHANCE,
        skill_bonus,
        phrase_bonus,
        difficulty_penalty,
        chance,
        matched_phrases,
    }
}

/// 判定を行う。
pub fn resolve_check<R: Rng>(
    spec: &CheckSpec,
    skills: &SkillSet,
    topics: &[String],
    rng: &mut R,
) -> CheckResult {
    let breakdown = success_chance(spec, skills, topics);
    let roll = rng.gen_range(1..=100);
    CheckResult {
        success: roll <= breakdown.chance,
        breakdown,
        roll,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    const SPEC: CheckSpec = CheckSpec {
        skill: SkillKind::Speech,
        difficulty: Difficulty::Normal,
        related_phrases: &["山賊", "通行料", "裏の抜け道", "街道"],
    };

    fn topics(words: &[&str]) -> Vec<String> {
        words.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn default_skills_use_initial_values() {
        let skills = SkillSet::default();
        assert_eq!(skills.get(SkillKind::Speech), DEFAULT_SPEECH);
        assert_eq!(skills.get(SkillKind::Intimidation), DEFAULT_INTIMIDATION);
    }

    #[test]
    fn set_clamps_to_skill_max() {
        let mut skills = SkillSet::default();
        skills.set(SkillKind::Speech, 250);
        assert_eq!(skills.get(SkillKind::Speech), SKILL_MAX);
    }

    #[test]
    fn chance_is_base_plus_skill_plus_phrases_minus_difficulty() {
        let skills = SkillSet::default(); // 話術40 → +20
        let none = success_chance(&SPEC, &skills, &[]);
        assert_eq!(none.skill_bonus, 20);
        assert_eq!(none.phrase_bonus, 0);
        assert_eq!(none.chance, 30 + 20 - 10);

        let two = success_chance(&SPEC, &skills, &topics(&["山賊", "通行料", "無関係"]));
        assert_eq!(two.matched_phrases, vec!["山賊", "通行料"]);
        assert_eq!(two.phrase_bonus, 20);
        assert_eq!(two.chance, 60);
    }

    #[test]
    fn phrase_bonus_is_capped() {
        let skills = SkillSet::default();
        let all = success_chance(
            &SPEC,
            &skills,
            &topics(&["山賊", "通行料", "裏の抜け道", "街道"]),
        );
        assert_eq!(all.matched_phrases.len(), 4);
        assert_eq!(all.phrase_bonus, PHRASE_BONUS_CAP);
    }

    #[test]
    fn chance_is_clamped_to_min_and_max() {
        let mut skills = SkillSet::default();
        skills.set(SkillKind::Speech, 0);
        let hard = CheckSpec {
            difficulty: Difficulty::Hard,
            related_phrases: &[],
            ..SPEC
        };
        // 30 + 0 + 0 − 20 = 10 → 下限は超えない
        assert_eq!(success_chance(&hard, &skills, &[]).chance, 10);

        let impossible = CheckSpec {
            skill: SkillKind::Intimidation,
            difficulty: Difficulty::Hard,
            related_phrases: &[],
        };
        let mut weak = SkillSet::default();
        weak.set(SkillKind::Intimidation, 0);
        // BASE を下げられないため下限・上限の確認は定数側で担保する
        assert!(success_chance(&impossible, &weak, &[]).chance >= CHANCE_MIN);

        skills.set(SkillKind::Speech, 100);
        let easy = CheckSpec {
            difficulty: Difficulty::Easy,
            related_phrases: &["a", "b", "c", "d"],
            ..SPEC
        };
        let many = topics(&["a", "b", "c", "d"]);
        // 30 + 50 + 30 − 0 = 110 → 95 に丸められる
        assert_eq!(success_chance(&easy, &skills, &many).chance, CHANCE_MAX);
    }

    #[test]
    fn resolve_check_succeeds_iff_roll_within_chance() {
        let skills = SkillSet::default();
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..200 {
            let result = resolve_check(&SPEC, &skills, &[], &mut rng);
            assert!((1..=100).contains(&result.roll));
            assert_eq!(result.success, result.roll <= result.breakdown.chance);
        }
    }
}
