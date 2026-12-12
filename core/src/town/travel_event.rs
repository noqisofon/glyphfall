//! ADR-0004（追記）/ ADR-0013: 旅の突発イベントに対する選択肢と、その効果の解決。
//!
//! 抽選エンジン（`event`）は「どのイベントが起きたか」までを担当し、ここがその後の
//! 「何を選べて、結果どうなるか」を担当する。Bevy 非依存。
//! 数値はすべて仮値で、この先頭の定数にまとめてある（PROGRESS.md にも一覧あり）。

use super::dialogue::GUILD_LICENSE_ITEM;
use crate::event::SuddenEventCategory;
use crate::party::{Influence, MentalState, PartyMember, Personality, PlayerInventory};
use crate::skill::{
    resolve_check, success_chance, ChanceBreakdown, CheckResult, CheckSpec, Difficulty, SkillKind,
    SkillSet,
};
use rand::Rng;

// ── 仮値の定数 ───────────────────────────────────────────

/// 山賊に交渉が通ったときに払う通行料(G)。所持金が足りなければ持ち金すべて。
pub const BANDIT_TOLL_GOLD: i32 = 15;
/// 行き倒れを助けるのに使う品。
pub const DYING_TRAVELER_HEAL_ITEM: &str = "やくそう";
/// 行き倒れを助けた礼金(G)。
pub const DYING_TRAVELER_REWARD_GOLD: i32 = 30;
/// 行き倒れを助けたときの評判の増減。
pub const DYING_TRAVELER_HELP_REPUTATION: i32 = 1;
/// 行き倒れを見捨てたときの評判の増減。
pub const DYING_TRAVELER_IGNORE_REPUTATION: i32 = -1;
/// 検問の通行税(G)。冒険者ギルド免許があれば免除。
pub const CHECKPOINT_TOLL_GOLD: i32 = 20;
/// 評判がこの値以下だと通行税が倍になる。
pub const CHECKPOINT_LOW_REPUTATION: i32 = -3;
/// 通行税を払えないとき足止めされる日数。
pub const CHECKPOINT_DELAY_DAYS: u32 = 1;
/// 天候急変で増える所要日数。
pub const WEATHER_DELAY_DAYS: u32 = 1;
/// 同行できるパーティ人数（主人公を含む）。満員なら控え（`ReserveRoster`）に入る。
pub const PARTY_CAPACITY: usize = 4;
/// 仲間候補の初期影響度。
pub const COMPANION_INITIAL_INFLUENCE: u8 = 50;

// ── ちしき（フレーズ所持）による結果の分岐 ────────────────
// 確率の加算（`related_phrases`）とは別に、特定のフレーズを手帳に持っていると結果そのものが変わる。

/// 山賊との交渉: このフレーズがあると通行料が値切れる。
pub const BANDIT_TOLL_PHRASE: &str = "通行料";
/// 値切った通行料(G)。
pub const BANDIT_TOLL_GOLD_DISCOUNTED: i32 = 5;
/// 山賊を避ける: このフレーズがあると判定なしで抜け道に逃げ込める。
pub const BANDIT_SHORTCUT_PHRASE: &str = "裏の抜け道";
/// 仲間候補: 関連フレーズをこの件数以上持っていると、判定なしで加入する。
pub const COMPANION_AUTO_JOIN_PHRASES: usize = 3;
/// 行き倒れ: このフレーズがあると、やくそうが無くても応急処置で助けられる。
pub const DYING_FIRST_AID_PHRASE: &str = "冒険者ギルド";
/// 応急処置で助けた場合の礼金(G)。
pub const DYING_FIRST_AID_REWARD_GOLD: i32 = 15;
/// 検問: 免許が無くてもこのフレーズがあれば通行税が半額になる。
pub const CHECKPOINT_GUILD_PHRASE: &str = "冒険者ギルド";
/// 検問: このフレーズがあると検問を迂回できる（税は0Gだが日数が増える）。
pub const CHECKPOINT_DETOUR_PHRASE: &str = "裏の抜け道";
/// 迂回で増える所要日数。
pub const CHECKPOINT_DETOUR_DAYS: u32 = 1;
/// 天候急変: このフレーズがあると洞穴で雨をしのげ、日数が増えない。
pub const WEATHER_SHELTER_PHRASE: &str = "洞穴";

// ── 判定条件 ─────────────────────────────────────────────

/// 山賊との交渉（話術）。
pub const BANDIT_NEGOTIATE_CHECK: CheckSpec = CheckSpec {
    skill: SkillKind::Speech,
    difficulty: Difficulty::Normal,
    related_phrases: &["山賊", "通行料", "裏の抜け道", "追手からの逃亡"],
};

/// 山賊を避ける（威圧）。
pub const BANDIT_AVOID_CHECK: CheckSpec = CheckSpec {
    skill: SkillKind::Intimidation,
    difficulty: Difficulty::Hard,
    related_phrases: &["街道", "この先", "洞穴", "裏の抜け道"],
};

/// 仲間候補を口説く（話術）。関連フレーズは候補ごとに持つ。
pub const COMPANION_RECRUIT_DIFFICULTY: Difficulty = Difficulty::Hard;

/// 旅先で出会う仲間候補の定義。
#[derive(Clone, Copy, Debug)]
pub struct CompanionCandidate {
    pub name: &'static str,
    pub job: &'static str,
    pub personality: Personality,
    pub hp: i32,
    pub mp: i32,
    /// 手帳にあると加入しやすくなるフレーズ。
    pub related_phrases: &'static [&'static str],
    pub intro: &'static str,
}

pub const COMPANION_CANDIDATES: [CompanionCandidate; 2] = [
    CompanionCandidate {
        name: "旅の剣士カイ",
        job: "けんし",
        personality: Personality::Loyal,
        hp: 34,
        mp: 4,
        related_phrases: &[
            "冒険者ギルド",
            "冒険者ギルド免許",
            "封魔の迷宮",
            "復讐の誓い",
        ],
        intro: "街道脇で剣の手入れをしていた旅の剣士カイが、こちらに気づいて顔を上げた。",
    },
    CompanionCandidate {
        name: "流れの薬師ユナ",
        job: "くすし",
        personality: Personality::Coward,
        hp: 22,
        mp: 18,
        related_phrases: &["人を探している", "洞穴", "光のオーブ"],
        intro: "薬草籠を背負った薬師ユナが、道端で物言いたげにこちらを見ている。",
    },
];

impl CompanionCandidate {
    pub fn recruit_check(&self) -> CheckSpec {
        CheckSpec {
            skill: SkillKind::Speech,
            difficulty: COMPANION_RECRUIT_DIFFICULTY,
            related_phrases: self.related_phrases,
        }
    }

    fn to_member(self) -> PartyMember {
        PartyMember::new(
            self.name,
            self.job,
            Influence::new_natural(COMPANION_INITIAL_INFLUENCE),
            MentalState::Normal,
            self.personality,
        )
        .with_stats(self.hp, self.mp)
    }
}

// ── 選択肢 ───────────────────────────────────────────────

/// 突発イベントでプレイヤーが選べる行動。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventChoice {
    /// 戦う。
    Fight,
    /// 山賊と交渉する（話術）。
    Negotiate,
    /// 山賊をにらんで避ける（威圧）。
    Avoid,
    /// 仲間候補に声をかける（話術）。
    Recruit,
    /// 行き倒れを助ける。
    Help,
    /// 立ち去る・見捨てる。
    Leave,
    /// 選択肢のないイベントに応じる（検問・天候・クマ）。
    Proceed,
}

impl EventChoice {
    pub fn label(&self, category: SuddenEventCategory) -> &'static str {
        match (self, category) {
            (EventChoice::Fight, _) => "戦う",
            (EventChoice::Negotiate, _) => "交渉する",
            (EventChoice::Avoid, _) => "避ける",
            (EventChoice::Recruit, _) => "声をかける",
            (EventChoice::Help, _) => "助ける",
            (EventChoice::Leave, SuddenEventCategory::PotentialCompanion) => "見送る",
            (EventChoice::Leave, _) => "見捨てる",
            (EventChoice::Proceed, SuddenEventCategory::WildAnimal) => "戦う",
            (EventChoice::Proceed, _) => "先へ進む",
        }
    }
}

/// カテゴリごとに選べる行動。先頭から [1][2][3] に割り当てる。
/// 1件だけなら Space/Enter で選ぶ。
pub fn available_choices(category: SuddenEventCategory) -> &'static [EventChoice] {
    match category {
        SuddenEventCategory::Bandit => &[
            EventChoice::Fight,
            EventChoice::Negotiate,
            EventChoice::Avoid,
        ],
        SuddenEventCategory::PotentialCompanion => &[EventChoice::Recruit, EventChoice::Leave],
        SuddenEventCategory::DyingTraveler => &[EventChoice::Help, EventChoice::Leave],
        SuddenEventCategory::WildAnimal
        | SuddenEventCategory::Checkpoint
        | SuddenEventCategory::WeatherShift => &[EventChoice::Proceed],
    }
}

/// 選択肢が技能判定を伴うなら、その条件を返す（成功値の事前表示に使う）。
pub fn choice_check(
    category: SuddenEventCategory,
    choice: EventChoice,
    candidate_index: usize,
) -> Option<CheckSpec> {
    match (category, choice) {
        (SuddenEventCategory::Bandit, EventChoice::Negotiate) => Some(BANDIT_NEGOTIATE_CHECK),
        (SuddenEventCategory::Bandit, EventChoice::Avoid) => Some(BANDIT_AVOID_CHECK),
        (SuddenEventCategory::PotentialCompanion, EventChoice::Recruit) => {
            Some(COMPANION_CANDIDATES[candidate_index % COMPANION_CANDIDATES.len()].recruit_check())
        }
        _ => None,
    }
}

// ── 事前の見通し ─────────────────────────────────────────

/// 技能判定を伴う選択肢の見通し（選ぶ前の画面表示に使う）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChoiceForecast {
    /// ちしきがあるので、出目に関係なく成功する。
    Certain { skill: SkillKind },
    /// 出目で決まる。
    Roll {
        skill: SkillKind,
        breakdown: ChanceBreakdown,
    },
}

/// 選択肢の見通しを返す。技能判定を伴わない選択肢は `None`。
pub fn choice_forecast(
    category: SuddenEventCategory,
    choice: EventChoice,
    candidate_index: usize,
    inventory: &PlayerInventory,
    skills: &SkillSet,
) -> Option<ChoiceForecast> {
    let spec = choice_check(category, choice, candidate_index)?;
    let skill = spec.skill;
    Some(
        if succeeds_without_roll(category, choice, candidate_index, inventory) {
            ChoiceForecast::Certain { skill }
        } else {
            ChoiceForecast::Roll {
                skill,
                breakdown: success_chance(&spec, skills, &inventory.topics),
            }
        },
    )
}

/// ちしき（フレーズ所持）によって、判定なしで成功するか。表示と解決で共通に使う。
fn succeeds_without_roll(
    category: SuddenEventCategory,
    choice: EventChoice,
    candidate_index: usize,
    inventory: &PlayerInventory,
) -> bool {
    match (category, choice) {
        (SuddenEventCategory::Bandit, EventChoice::Avoid) => {
            inventory.has_topic(BANDIT_SHORTCUT_PHRASE)
        }
        (SuddenEventCategory::PotentialCompanion, EventChoice::Recruit) => {
            let candidate = COMPANION_CANDIDATES[candidate_index % COMPANION_CANDIDATES.len()];
            known_phrase_count(candidate.related_phrases, inventory) >= COMPANION_AUTO_JOIN_PHRASES
        }
        _ => false,
    }
}

/// `phrases` のうち手帳にある件数。
fn known_phrase_count(phrases: &[&str], inventory: &PlayerInventory) -> usize {
    phrases.iter().filter(|p| inventory.has_topic(p)).count()
}

// ── 解決 ─────────────────────────────────────────────────

/// 仲間の加入先。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompanionPlacement {
    Party,
    Reserve,
}

/// 解決の結果、旅がどう進むか。
#[derive(Clone, Debug)]
pub enum EventEffect {
    /// 戦闘に入る。
    StartBattle,
    /// 旅を続ける。`extra_days` だけ所要日数が増える。
    Continue { extra_days: u32 },
    /// 仲間が加わり、旅を続ける。
    CompanionJoins {
        member: PartyMember,
        placement: CompanionPlacement,
    },
}

#[derive(Clone, Debug)]
pub struct EventResolution {
    pub message: String,
    pub effect: EventEffect,
}

/// 解決に必要な、変更される所持品と読み取り専用の技能・パーティ人数。
pub struct EventContext<'a> {
    pub inventory: &'a mut PlayerInventory,
    pub skills: &'a SkillSet,
    /// 現在のパーティ人数（主人公を含む）。
    pub party_len: usize,
}

/// 判定結果を1行の説明にする（例: 「話術40 + フレーズ2 → 成功値60% / 出目31」）。
pub fn describe_check(spec: &CheckSpec, result: &CheckResult) -> String {
    let b = &result.breakdown;
    let phrases = if b.matched_phrases.is_empty() {
        String::new()
    } else {
        format!("（{}）", b.matched_phrases.join("・"))
    };
    format!(
        "【{}判定】成功値{}% = 基礎{} + 技能{} + フレーズ{}{} − 難度{} / 出目{} → {}",
        spec.skill.label(),
        b.chance,
        b.base,
        b.skill_bonus,
        b.phrase_bonus,
        phrases,
        b.difficulty_penalty,
        result.roll,
        if result.success { "成功" } else { "失敗" }
    )
}

/// 選択肢を解決する。`choice` が `available_choices(category)` に無ければ `None`。
///
/// `candidate_index` は仲間候補イベントで使う候補（`COMPANION_CANDIDATES` の添字）。
pub fn resolve_event<R: Rng>(
    category: SuddenEventCategory,
    choice: EventChoice,
    candidate_index: usize,
    ctx: &mut EventContext,
    rng: &mut R,
) -> Option<EventResolution> {
    if !available_choices(category).contains(&choice) {
        return None;
    }
    let resolution = match (category, choice) {
        (SuddenEventCategory::Bandit, EventChoice::Fight) => EventResolution {
            message: "武器を構えた！ 山賊が襲いかかってくる！".into(),
            effect: EventEffect::StartBattle,
        },
        (SuddenEventCategory::Bandit, EventChoice::Negotiate) => {
            let result = resolve_check(
                &BANDIT_NEGOTIATE_CHECK,
                ctx.skills,
                &ctx.inventory.topics,
                rng,
            );
            let detail = describe_check(&BANDIT_NEGOTIATE_CHECK, &result);
            if result.success {
                let known = ctx.inventory.has_topic(BANDIT_TOLL_PHRASE);
                let base = if known {
                    BANDIT_TOLL_GOLD_DISCOUNTED
                } else {
                    BANDIT_TOLL_GOLD
                };
                let toll = base.min(ctx.inventory.gold).max(0);
                ctx.inventory.gold -= toll;
                // 所持金0Gでも交渉は成功しうる（仕様。りひにー確認 2026-12-12）。文言だけ変える
                let message = if toll == 0 {
                    format!(
                        "{detail}\n交渉が通った。奪うものがないと見て、山賊は舌打ちして道を空けた。"
                    )
                } else {
                    let note = if known {
                        "「通行料」の相場を知っていたので値切れた。"
                    } else {
                        ""
                    };
                    format!(
                        "{detail}\n交渉が通った。{note}通行料として{toll}Gを渡すと、山賊たちは道を空けた。"
                    )
                };
                EventResolution {
                    message,
                    effect: EventEffect::Continue { extra_days: 0 },
                }
            } else {
                EventResolution {
                    message: format!("{detail}\n交渉は決裂した！ 山賊が武器を抜いた！"),
                    effect: EventEffect::StartBattle,
                }
            }
        }
        (SuddenEventCategory::Bandit, EventChoice::Avoid)
            if succeeds_without_roll(category, choice, candidate_index, ctx.inventory) =>
        {
            EventResolution {
                message: "「裏の抜け道」を知っていた。山賊に気づかれる前に脇道へ逃げ込み、やり過ごした。"
                    .into(),
                effect: EventEffect::Continue { extra_days: 0 },
            }
        }
        (SuddenEventCategory::Bandit, EventChoice::Avoid) => {
            let result = resolve_check(&BANDIT_AVOID_CHECK, ctx.skills, &ctx.inventory.topics, rng);
            let detail = describe_check(&BANDIT_AVOID_CHECK, &result);
            if result.success {
                EventResolution {
                    message: format!(
                        "{detail}\nにらみを利かせて悠然と通り抜けた。山賊は手出しできなかった。"
                    ),
                    effect: EventEffect::Continue { extra_days: 0 },
                }
            } else {
                EventResolution {
                    message: format!("{detail}\n見透かされた！ 山賊が行く手をふさぐ！"),
                    effect: EventEffect::StartBattle,
                }
            }
        }
        (SuddenEventCategory::WildAnimal, EventChoice::Proceed) => EventResolution {
            message: "武器を構えた！ クマが迫ってくる！".into(),
            effect: EventEffect::StartBattle,
        },
        (SuddenEventCategory::PotentialCompanion, EventChoice::Recruit) => {
            let candidate = COMPANION_CANDIDATES[candidate_index % COMPANION_CANDIDATES.len()];
            let spec = candidate.recruit_check();
            let known = known_phrase_count(candidate.related_phrases, ctx.inventory);
            let auto_join =
                succeeds_without_roll(category, choice, candidate_index, ctx.inventory);
            // 判定なしで加入するときは乱数を消費しない（シード固定時の出目をずらさないため）
            let rolled = (!auto_join)
                .then(|| resolve_check(&spec, ctx.skills, &ctx.inventory.topics, rng));
            let detail = match &rolled {
                None => format!("共通の話題を{known}件知っていた。"),
                Some(result) => describe_check(&spec, result),
            };
            if rolled.as_ref().is_none_or(|result| result.success) {
                let placement = if ctx.party_len < PARTY_CAPACITY {
                    CompanionPlacement::Party
                } else {
                    CompanionPlacement::Reserve
                };
                let join_note = match placement {
                    CompanionPlacement::Party => "旅の仲間に加わった！",
                    CompanionPlacement::Reserve => "同行はできないが、控えの仲間として名を連ねた。",
                };
                EventResolution {
                    message: format!("{detail}\n{}は話を聞き、{join_note}", candidate.name),
                    effect: EventEffect::CompanionJoins {
                        member: candidate.to_member(),
                        placement,
                    },
                }
            } else {
                EventResolution {
                    message: format!(
                        "{detail}\n{}は首を横に振り、街道の先へ去っていった。（一期一会）",
                        candidate.name
                    ),
                    effect: EventEffect::Continue { extra_days: 0 },
                }
            }
        }
        (SuddenEventCategory::PotentialCompanion, EventChoice::Leave) => EventResolution {
            message: "声をかけず、そっと見送った。".into(),
            effect: EventEffect::Continue { extra_days: 0 },
        },
        (SuddenEventCategory::DyingTraveler, EventChoice::Help) => {
            if ctx.inventory.remove_item(DYING_TRAVELER_HEAL_ITEM) {
                ctx.inventory.add_gold(DYING_TRAVELER_REWARD_GOLD);
                ctx.inventory.reputation += DYING_TRAVELER_HELP_REPUTATION;
                EventResolution {
                    message: format!(
                        "【{DYING_TRAVELER_HEAL_ITEM}】を使って手当てをした。旅人は礼を言い、{DYING_TRAVELER_REWARD_GOLD}Gを差し出した。（評判+{DYING_TRAVELER_HELP_REPUTATION}）"
                    ),
                    effect: EventEffect::Continue { extra_days: 0 },
                }
            } else if ctx.inventory.has_topic(DYING_FIRST_AID_PHRASE) {
                ctx.inventory.add_gold(DYING_FIRST_AID_REWARD_GOLD);
                ctx.inventory.reputation += DYING_TRAVELER_HELP_REPUTATION;
                EventResolution {
                    message: format!(
                        "【{DYING_TRAVELER_HEAL_ITEM}】は無いが、「{DYING_FIRST_AID_PHRASE}」で学んだ応急処置で旅人を助けた。{DYING_FIRST_AID_REWARD_GOLD}Gの礼を受け取った。（評判+{DYING_TRAVELER_HELP_REPUTATION}）"
                    ),
                    effect: EventEffect::Continue { extra_days: 0 },
                }
            } else {
                EventResolution {
                    message: format!(
                        "手当てに使える【{DYING_TRAVELER_HEAL_ITEM}】がない。何もしてやれず、その場を離れた。"
                    ),
                    effect: EventEffect::Continue { extra_days: 0 },
                }
            }
        }
        (SuddenEventCategory::DyingTraveler, EventChoice::Leave) => {
            ctx.inventory.reputation += DYING_TRAVELER_IGNORE_REPUTATION;
            EventResolution {
                message: format!(
                    "倒れた旅人を見捨てて先を急いだ。後味の悪さが残る。（評判{DYING_TRAVELER_IGNORE_REPUTATION}）"
                ),
                effect: EventEffect::Continue { extra_days: 0 },
            }
        }
        (SuddenEventCategory::Checkpoint, EventChoice::Proceed) => resolve_checkpoint(ctx),
        (SuddenEventCategory::WeatherShift, EventChoice::Proceed)
            if ctx.inventory.has_topic(WEATHER_SHELTER_PHRASE) =>
        {
            EventResolution {
                message: "「洞穴」の場所を知っていた。そこで雨をしのぎ、遅れずに先へ進めた。".into(),
                effect: EventEffect::Continue { extra_days: 0 },
            }
        }
        (SuddenEventCategory::WeatherShift, EventChoice::Proceed) => EventResolution {
            message: format!("雨宿りで足止めされ、到着が{WEATHER_DELAY_DAYS}日遅れそうだ。"),
            effect: EventEffect::Continue {
                extra_days: WEATHER_DELAY_DAYS,
            },
        },
        _ => return None,
    };
    Some(resolution)
}

fn resolve_checkpoint(ctx: &mut EventContext) -> EventResolution {
    if ctx.inventory.has_item(GUILD_LICENSE_ITEM) {
        return EventResolution {
            message: format!("衛兵は【{GUILD_LICENSE_ITEM}】を確かめ、無言で通してくれた。"),
            effect: EventEffect::Continue { extra_days: 0 },
        };
    }
    if ctx.inventory.has_topic(CHECKPOINT_DETOUR_PHRASE) {
        return EventResolution {
            message: format!(
                "「{CHECKPOINT_DETOUR_PHRASE}」を使って検問を迂回した。税は免れたが{CHECKPOINT_DETOUR_DAYS}日余計にかかる。"
            ),
            effect: EventEffect::Continue {
                extra_days: CHECKPOINT_DETOUR_DAYS,
            },
        };
    }
    let mut toll = if ctx.inventory.reputation <= CHECKPOINT_LOW_REPUTATION {
        CHECKPOINT_TOLL_GOLD * 2
    } else {
        CHECKPOINT_TOLL_GOLD
    };
    if ctx.inventory.has_topic(CHECKPOINT_GUILD_PHRASE) {
        toll /= 2;
    }
    if ctx.inventory.spend_gold(toll) {
        EventResolution {
            message: format!("身元を示すものがなく、通行税として{toll}Gを払って通された。"),
            effect: EventEffect::Continue { extra_days: 0 },
        }
    } else {
        EventResolution {
            message: format!(
                "通行税{toll}Gが払えず、検問で{CHECKPOINT_DELAY_DAYS}日足止めされた。"
            ),
            effect: EventEffect::Continue {
                extra_days: CHECKPOINT_DELAY_DAYS,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn inv(gold: i32) -> PlayerInventory {
        PlayerInventory {
            gold,
            items: vec![],
            topics: vec![],
            reputation: 0,
        }
    }

    fn resolve(
        category: SuddenEventCategory,
        choice: EventChoice,
        inventory: &mut PlayerInventory,
        party_len: usize,
        seed: u64,
    ) -> Option<EventResolution> {
        let skills = SkillSet::default();
        let mut ctx = EventContext {
            inventory,
            skills: &skills,
            party_len,
        };
        resolve_event(
            category,
            choice,
            0,
            &mut ctx,
            &mut StdRng::seed_from_u64(seed),
        )
    }

    #[test]
    fn unavailable_choice_is_rejected() {
        let mut i = inv(100);
        assert!(resolve(
            SuddenEventCategory::Checkpoint,
            EventChoice::Fight,
            &mut i,
            4,
            1
        )
        .is_none());
        assert!(resolve(SuddenEventCategory::Bandit, EventChoice::Help, &mut i, 4, 1).is_none());
    }

    #[test]
    fn every_category_offers_at_least_one_choice_that_resolves() {
        use SuddenEventCategory::*;
        for category in [
            Bandit,
            WildAnimal,
            PotentialCompanion,
            DyingTraveler,
            Checkpoint,
            WeatherShift,
        ] {
            for choice in available_choices(category) {
                let mut i = inv(100);
                assert!(
                    resolve(category, *choice, &mut i, 4, 1).is_some(),
                    "{category:?} {choice:?}"
                );
            }
        }
    }

    #[test]
    fn fight_and_bear_start_battle() {
        let mut i = inv(100);
        let r = resolve(
            SuddenEventCategory::Bandit,
            EventChoice::Fight,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert!(matches!(r.effect, EventEffect::StartBattle));
        let r = resolve(
            SuddenEventCategory::WildAnimal,
            EventChoice::Proceed,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert!(matches!(r.effect, EventEffect::StartBattle));
    }

    /// 出目が成功値に収まる種を探して、成功・失敗の両方の分岐を確かめる。
    fn outcomes(category: SuddenEventCategory, choice: EventChoice) -> (bool, bool) {
        let (mut seen_continue, mut seen_battle) = (false, false);
        for seed in 0..200 {
            let mut i = inv(100);
            let r = resolve(category, choice, &mut i, 4, seed).unwrap();
            match r.effect {
                EventEffect::StartBattle => seen_battle = true,
                _ => seen_continue = true,
            }
        }
        (seen_continue, seen_battle)
    }

    #[test]
    fn negotiate_and_avoid_can_succeed_or_fail_into_battle() {
        assert_eq!(
            outcomes(SuddenEventCategory::Bandit, EventChoice::Negotiate),
            (true, true)
        );
        assert_eq!(
            outcomes(SuddenEventCategory::Bandit, EventChoice::Avoid),
            (true, true)
        );
    }

    #[test]
    fn successful_negotiation_costs_toll_capped_by_gold() {
        for seed in 0..200 {
            let mut i = inv(10);
            let r = resolve(
                SuddenEventCategory::Bandit,
                EventChoice::Negotiate,
                &mut i,
                4,
                seed,
            )
            .unwrap();
            if matches!(r.effect, EventEffect::Continue { .. }) {
                assert_eq!(i.gold, 0); // 10G しか無ければ全額
                return;
            }
            assert_eq!(i.gold, 10); // 失敗は無料
        }
        panic!("成功する種が見つからない");
    }

    #[test]
    fn penniless_negotiation_succeeds_with_own_message() {
        for seed in 0..200 {
            let mut i = inv(0);
            let r = resolve(
                SuddenEventCategory::Bandit,
                EventChoice::Negotiate,
                &mut i,
                4,
                seed,
            )
            .unwrap();
            if matches!(r.effect, EventEffect::Continue { .. }) {
                assert_eq!(i.gold, 0);
                assert!(r.message.contains("奪うものがない"), "{}", r.message);
                assert!(!r.message.contains("0Gを渡す"), "{}", r.message);
                return;
            }
        }
        panic!("成功する種が見つからない");
    }

    #[test]
    fn related_phrases_raise_negotiation_success_rate() {
        let rate = |topics: &[&str]| {
            (0..2000u64)
                .filter(|seed| {
                    let mut i = inv(100);
                    i.topics = topics.iter().map(|t| t.to_string()).collect();
                    let r = resolve(
                        SuddenEventCategory::Bandit,
                        EventChoice::Negotiate,
                        &mut i,
                        4,
                        *seed,
                    )
                    .unwrap();
                    matches!(r.effect, EventEffect::Continue { .. })
                })
                .count()
        };
        let plain = rate(&[]);
        let informed = rate(&["山賊", "通行料", "裏の抜け道"]);
        assert!(informed > plain + 300, "{plain} → {informed}");
    }

    #[test]
    fn recruit_adds_to_party_or_reserve_by_capacity() {
        let skills = {
            let mut s = SkillSet::default();
            s.set(SkillKind::Speech, 100);
            s
        };
        let mut found = (false, false);
        for seed in 0..200 {
            for (party_len, slot) in [(2usize, 0usize), (PARTY_CAPACITY, 1)] {
                let mut i = inv(0);
                i.topics = COMPANION_CANDIDATES[0]
                    .related_phrases
                    .iter()
                    .map(|p| p.to_string())
                    .collect();
                let mut ctx = EventContext {
                    inventory: &mut i,
                    skills: &skills,
                    party_len,
                };
                let r = resolve_event(
                    SuddenEventCategory::PotentialCompanion,
                    EventChoice::Recruit,
                    0,
                    &mut ctx,
                    &mut StdRng::seed_from_u64(seed),
                )
                .unwrap();
                if let EventEffect::CompanionJoins { member, placement } = r.effect {
                    assert_eq!(member.name, "旅の剣士カイ");
                    let expected = if slot == 0 {
                        CompanionPlacement::Party
                    } else {
                        CompanionPlacement::Reserve
                    };
                    assert_eq!(placement, expected);
                    if slot == 0 {
                        found.0 = true
                    } else {
                        found.1 = true
                    }
                }
            }
        }
        assert_eq!(found, (true, true));
    }

    #[test]
    fn failed_recruit_does_not_add_member() {
        let mut skills = SkillSet::default();
        skills.set(SkillKind::Speech, 0);
        let mut saw_failure = false;
        for seed in 0..100 {
            let mut i = inv(0);
            let mut ctx = EventContext {
                inventory: &mut i,
                skills: &skills,
                party_len: 2,
            };
            let r = resolve_event(
                SuddenEventCategory::PotentialCompanion,
                EventChoice::Recruit,
                1,
                &mut ctx,
                &mut StdRng::seed_from_u64(seed),
            )
            .unwrap();
            if matches!(r.effect, EventEffect::Continue { .. }) {
                saw_failure = true;
                assert!(r.message.contains("流れの薬師ユナ"));
            }
        }
        assert!(saw_failure);
    }

    #[test]
    fn helping_traveler_costs_herb_and_pays_back() {
        let mut i = inv(10);
        i.items = vec!["やくそう".into()];
        let r = resolve(
            SuddenEventCategory::DyingTraveler,
            EventChoice::Help,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert!(matches!(r.effect, EventEffect::Continue { extra_days: 0 }));
        assert!(!i.has_item("やくそう"));
        assert_eq!(i.gold, 10 + DYING_TRAVELER_REWARD_GOLD);
        assert_eq!(i.reputation, DYING_TRAVELER_HELP_REPUTATION);
    }

    #[test]
    fn helping_without_herb_changes_nothing() {
        let mut i = inv(10);
        resolve(
            SuddenEventCategory::DyingTraveler,
            EventChoice::Help,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert_eq!((i.gold, i.reputation), (10, 0));
    }

    #[test]
    fn ignoring_traveler_lowers_reputation() {
        let mut i = inv(10);
        resolve(
            SuddenEventCategory::DyingTraveler,
            EventChoice::Leave,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert_eq!(i.reputation, DYING_TRAVELER_IGNORE_REPUTATION);
    }

    #[test]
    fn checkpoint_license_toll_and_delay() {
        // 免許あり: 無料
        let mut i = inv(100);
        i.items = vec![GUILD_LICENSE_ITEM.into()];
        let r = resolve(
            SuddenEventCategory::Checkpoint,
            EventChoice::Proceed,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert!(matches!(r.effect, EventEffect::Continue { extra_days: 0 }));
        assert_eq!(i.gold, 100);

        // 免許なし: 通行税
        let mut i = inv(100);
        resolve(
            SuddenEventCategory::Checkpoint,
            EventChoice::Proceed,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert_eq!(i.gold, 100 - CHECKPOINT_TOLL_GOLD);

        // 評判が低いと倍額
        let mut i = inv(100);
        i.reputation = CHECKPOINT_LOW_REPUTATION;
        resolve(
            SuddenEventCategory::Checkpoint,
            EventChoice::Proceed,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert_eq!(i.gold, 100 - CHECKPOINT_TOLL_GOLD * 2);

        // 払えないと足止め（所持金は減らない）
        let mut i = inv(5);
        let r = resolve(
            SuddenEventCategory::Checkpoint,
            EventChoice::Proceed,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert!(
            matches!(r.effect, EventEffect::Continue { extra_days } if extra_days == CHECKPOINT_DELAY_DAYS)
        );
        assert_eq!(i.gold, 5);
    }

    #[test]
    fn weather_adds_days() {
        let mut i = inv(0);
        let r = resolve(
            SuddenEventCategory::WeatherShift,
            EventChoice::Proceed,
            &mut i,
            4,
            1,
        )
        .unwrap();
        assert!(
            matches!(r.effect, EventEffect::Continue { extra_days } if extra_days == WEATHER_DELAY_DAYS)
        );
    }
    fn inv_with(gold: i32, topics: &[&str]) -> PlayerInventory {
        let mut i = inv(gold);
        i.topics = topics.iter().map(|t| t.to_string()).collect();
        i
    }

    #[test]
    fn toll_phrase_discounts_bandit_toll() {
        for seed in 0..200 {
            let mut i = inv_with(100, &[BANDIT_TOLL_PHRASE]);
            let r = resolve(SuddenEventCategory::Bandit, EventChoice::Negotiate, &mut i, 4, seed)
                .unwrap();
            if matches!(r.effect, EventEffect::Continue { .. }) {
                assert_eq!(i.gold, 100 - BANDIT_TOLL_GOLD_DISCOUNTED);
                return;
            }
        }
        panic!("交渉が一度も成功しなかった");
    }

    #[test]
    fn shortcut_phrase_avoids_bandit_without_roll() {
        for seed in 0..50 {
            let mut i = inv_with(100, &[BANDIT_SHORTCUT_PHRASE]);
            let r = resolve(SuddenEventCategory::Bandit, EventChoice::Avoid, &mut i, 4, seed)
                .unwrap();
            assert!(matches!(r.effect, EventEffect::Continue { extra_days: 0 }));
        }
    }

    #[test]
    fn many_related_phrases_auto_recruit() {
        // 候補0（カイ）の関連フレーズを3件
        for seed in 0..50 {
            let mut i = inv_with(0, &["冒険者ギルド", "冒険者ギルド免許", "封魔の迷宮"]);
            let r = resolve(
                SuddenEventCategory::PotentialCompanion,
                EventChoice::Recruit,
                &mut i,
                2,
                seed,
            )
            .unwrap();
            assert!(matches!(r.effect, EventEffect::CompanionJoins { .. }));
        }
    }

    #[test]
    fn auto_recruit_does_not_consume_rng() {
        use rand::RngCore;
        let skills = SkillSet::default();
        let mut i = inv_with(0, &["冒険者ギルド", "冒険者ギルド免許", "封魔の迷宮"]);
        let mut ctx = EventContext {
            inventory: &mut i,
            skills: &skills,
            party_len: 2,
        };
        let mut rng = StdRng::seed_from_u64(7);
        resolve_event(
            SuddenEventCategory::PotentialCompanion,
            EventChoice::Recruit,
            0,
            &mut ctx,
            &mut rng,
        )
        .unwrap();
        assert_eq!(rng.next_u64(), StdRng::seed_from_u64(7).next_u64());
    }

    fn forecast(
        category: SuddenEventCategory,
        choice: EventChoice,
        topics: &[&str],
    ) -> Option<ChoiceForecast> {
        choice_forecast(
            category,
            choice,
            0,
            &inv_with(0, topics),
            &SkillSet::default(),
        )
    }

    #[test]
    fn forecast_is_certain_only_when_knowledge_skips_the_roll() {
        use SuddenEventCategory::*;
        assert!(matches!(
            forecast(Bandit, EventChoice::Avoid, &[BANDIT_SHORTCUT_PHRASE]),
            Some(ChoiceForecast::Certain { .. })
        ));
        // 交渉は「裏の抜け道」を持っていても出目で決まる
        assert!(matches!(
            forecast(Bandit, EventChoice::Negotiate, &[BANDIT_SHORTCUT_PHRASE]),
            Some(ChoiceForecast::Roll { .. })
        ));
        // 仲間の勧誘は関連フレーズ2件では出目、3件で確実
        let two = ["冒険者ギルド", "封魔の迷宮"];
        assert!(matches!(
            forecast(PotentialCompanion, EventChoice::Recruit, &two),
            Some(ChoiceForecast::Roll { .. })
        ));
        let three = ["冒険者ギルド", "冒険者ギルド免許", "封魔の迷宮"];
        assert!(matches!(
            forecast(PotentialCompanion, EventChoice::Recruit, &three),
            Some(ChoiceForecast::Certain { .. })
        ));
        // 判定の無い選択肢には見通しが無い
        assert_eq!(forecast(Bandit, EventChoice::Fight, &[]), None);
    }

    #[test]
    fn first_aid_phrase_helps_without_herb() {
        let mut i = inv_with(0, &[DYING_FIRST_AID_PHRASE]);
        let r = resolve(SuddenEventCategory::DyingTraveler, EventChoice::Help, &mut i, 4, 1)
            .unwrap();
        assert!(matches!(r.effect, EventEffect::Continue { extra_days: 0 }));
        assert_eq!(i.gold, DYING_FIRST_AID_REWARD_GOLD);
        assert_eq!(i.reputation, DYING_TRAVELER_HELP_REPUTATION);
    }

    #[test]
    fn checkpoint_guild_phrase_halves_toll_and_detour_skips_it() {
        let mut i = inv_with(100, &[CHECKPOINT_GUILD_PHRASE]);
        resolve(SuddenEventCategory::Checkpoint, EventChoice::Proceed, &mut i, 4, 1).unwrap();
        assert_eq!(i.gold, 100 - CHECKPOINT_TOLL_GOLD / 2);

        let mut i = inv_with(100, &[CHECKPOINT_DETOUR_PHRASE]);
        let r = resolve(SuddenEventCategory::Checkpoint, EventChoice::Proceed, &mut i, 4, 1)
            .unwrap();
        assert_eq!(i.gold, 100);
        assert!(matches!(
            r.effect,
            EventEffect::Continue { extra_days } if extra_days == CHECKPOINT_DETOUR_DAYS
        ));
    }

    #[test]
    fn shelter_phrase_cancels_weather_delay() {
        let mut i = inv_with(0, &[WEATHER_SHELTER_PHRASE]);
        let r = resolve(SuddenEventCategory::WeatherShift, EventChoice::Proceed, &mut i, 4, 1)
            .unwrap();
        assert!(matches!(r.effect, EventEffect::Continue { extra_days: 0 }));
    }
}
