//! ADR-0004 / ADR-0013 / ADR-0026: 街道旅シミュレーション
//!
//! 旅計画（移動先×姿勢×手段）と暗転ファストトラベル進行ステートマシン。

use super::map::AreaId;
use super::movement::Position;
use super::travel_event::{EventEffect, EventResolution, COMPANION_CANDIDATES};
use crate::event::{
    try_trigger_sudden_event, SuddenEventCategory, SuddenEventHistory, SuddenEventRegistry,
    SuddenEventTriggered,
};

/// 移動姿勢（ADR-0004）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TravelPosture {
    Cautious,
    #[default]
    Normal,
    Bold,
}

impl TravelPosture {
    pub const ALL: [TravelPosture; 3] = [
        TravelPosture::Cautious,
        TravelPosture::Normal,
        TravelPosture::Bold,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            TravelPosture::Cautious => "慎重に",
            TravelPosture::Normal => "普通に",
            TravelPosture::Bold => "大胆に",
        }
    }

    /// 基礎エンカウント確率
    pub fn base_probability(&self) -> f32 {
        match self {
            TravelPosture::Cautious => 0.15,
            TravelPosture::Normal => 0.35,
            TravelPosture::Bold => 0.65,
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            TravelPosture::Cautious => "警戒を怠らず進む。遭遇率: 15% / 所要日数: +1日",
            TravelPosture::Normal => "無理のないペースで進む。遭遇率: 35% / 所要日数: 基準",
            TravelPosture::Bold => "危険を承知で急行する。遭遇率: 65% / 所要日数: 1日短縮",
        }
    }
}

/// 移動手段（ADR-0026）
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TravelTransport {
    #[default]
    Foot,
    Horse,
    Carriage,
}

impl TravelTransport {
    pub const ALL: [TravelTransport; 3] = [
        TravelTransport::Foot,
        TravelTransport::Horse,
        TravelTransport::Carriage,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            TravelTransport::Foot => "徒歩",
            TravelTransport::Horse => "馬",
            TravelTransport::Carriage => "乗合馬車",
        }
    }

    /// 必要費用（フォリン / G）
    pub fn cost(&self) -> i32 {
        match self {
            TravelTransport::Foot => 0,
            TravelTransport::Horse => 40,
            TravelTransport::Carriage => 80,
        }
    }

    /// イベント基礎確率の倍率（ADR-0026: 徒歩1.0 / 馬0.8 / 馬車1.2）
    pub fn encounter_multiplier(&self) -> f32 {
        match self {
            TravelTransport::Foot => 1.0,
            TravelTransport::Horse => 0.8,
            TravelTransport::Carriage => 1.2,
        }
    }

    /// 基準所要日数
    pub fn base_days(&self) -> u32 {
        match self {
            TravelTransport::Foot => 3,
            TravelTransport::Horse => 1,
            TravelTransport::Carriage => 2,
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            TravelTransport::Foot => "自らの足で歩く。費用: 0G / 所要: 3日 / 安全度: 基準",
            TravelTransport::Horse => {
                "貸し馬で疾走する。費用: 40G / 所要: 1日 / 安全度: 高め (少人数)"
            }
            TravelTransport::Carriage => {
                "乗合馬車に乗る。費用: 80G / 所要: 2日 / 安全度: 山賊注意 (目立つ)"
            }
        }
    }
}

/// 峠を越える道で増える所要日数（仮値）
pub const PASS_EXTRA_DAYS: u32 = 2;
/// 峠の山賊の台詞
pub const PASS_AMBUSH_MESSAGE: &str = "峠の隘路で、待ち伏せていた山賊が行く手をふさいだ！";

/// 区域から旅立てる行き先と到着位置。先頭から [1][2] に割り当てる。
pub fn destinations_from(area: AreaId) -> &'static [(AreaId, Position)] {
    match area {
        AreaId::Town => &[
            (AreaId::Village, Position { x: 44, y: 6 }),
            (AreaId::PassCity, Position { x: 1, y: 6 }),
        ],
        _ => &[(AreaId::Town, Position { x: 1, y: 6 })],
    }
}

/// 姿勢「慎重に」で増える所要日数（2026-12-24 りひにー決定）
pub const CAUTIOUS_EXTRA_DAYS: u32 = 1;

/// 治安による遭遇率倍率の基準となる襲撃率（%/日）。世界の襲撃率がこれと等しければ倍率1.0（仮値）
pub const SECURITY_BASELINE_RAID_PERCENT: u8 = 10;
/// 治安による遭遇率倍率の上限（仮値。2026-12-24 の決定「上限を設ける」の値は実装時の仮置き）
pub const SECURITY_MULTIPLIER_MAX: f32 = 2.0;

/// 世界の襲撃率（%/日）から、姿勢別遭遇率に掛ける倍率を求める（襲撃率 ÷ 基準10%、上限つき）。
pub fn security_multiplier(raid_percent: u8) -> f32 {
    (raid_percent as f32 / SECURITY_BASELINE_RAID_PERCENT as f32).min(SECURITY_MULTIPLIER_MAX)
}

/// 馬車の耐久度の初期値（`carriage_wear_per_day` は耐久度100スタート想定）
pub const CARRIAGE_MAX_DURABILITY: u32 = 100;

/// 馬車の耐久度を考慮した道のり（2026-12-24 決定: 耐久度0になったら残りは徒歩）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriageTrip {
    /// 馬車に乗って進んだ日数
    pub carriage_days: u32,
    /// 馬車が壊れ、徒歩で進む日数（仮: 馬車の残り日数 × 徒歩/馬車の基準日数比、切り上げ）
    pub foot_days: u32,
    /// 旅のあとの耐久度（0で下限）
    pub durability_after: u32,
}

impl CarriageTrip {
    pub fn total_days(&self) -> u32 {
        self.carriage_days + self.foot_days
    }
}

/// 馬車で `carriage_days` 日かかる道のりを、耐久度 `durability`・1日の減衰 `wear_per_day` で進んだ結果。
pub fn carriage_trip(durability: u32, wear_per_day: u32, carriage_days: u32) -> CarriageTrip {
    let ride_days = if wear_per_day == 0 {
        carriage_days
    } else {
        // 耐久度が尽きる日までは乗れる（尽きた日の分は乗ったことにする）
        durability.div_ceil(wear_per_day).min(carriage_days)
    };
    let durability_after = durability.saturating_sub(wear_per_day.saturating_mul(ride_days));
    let left = carriage_days - ride_days;
    let foot_days = (left * TravelTransport::Foot.base_days())
        .div_ceil(TravelTransport::Carriage.base_days());
    CarriageTrip {
        carriage_days: ride_days,
        foot_days,
        durability_after,
    }
}

/// 旅の計画
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TravelPlan {
    pub from_area: AreaId,
    pub destination: AreaId,
    pub posture: TravelPosture,
    pub transport: TravelTransport,
}

impl Default for TravelPlan {
    fn default() -> Self {
        Self {
            from_area: AreaId::Town,
            destination: AreaId::Village,
            posture: TravelPosture::Normal,
            transport: TravelTransport::Foot,
        }
    }
}

impl TravelPlan {
    pub fn new(
        from_area: AreaId,
        destination: AreaId,
        posture: TravelPosture,
        transport: TravelTransport,
    ) -> Self {
        Self {
            from_area,
            destination,
            posture,
            transport,
        }
    }

    /// 姿勢別の基礎遭遇率に移動手段の倍率を掛けた、1日あたりのイベント基礎確率（0.0..=1.0）
    pub fn encounter_probability(&self) -> f32 {
        (self.posture.base_probability() * self.transport.encounter_multiplier()).clamp(0.0, 1.0)
    }

    /// [`Self::encounter_probability`] に治安（世界の襲撃率 %/日）の倍率を掛けたもの（0.0..=1.0）。
    pub fn encounter_probability_in_world(&self, raid_percent: u8) -> f32 {
        (self.encounter_probability() * security_multiplier(raid_percent)).clamp(0.0, 1.0)
    }

    /// 峠を越える道かどうか（行き帰りとも）
    pub fn crosses_pass(&self) -> bool {
        self.from_area == AreaId::PassCity || self.destination == AreaId::PassCity
    }

    /// 姿勢と手段から総所要日数を算出
    pub fn calculate_total_days(&self) -> u32 {
        let mut base = self.transport.base_days();
        if self.crosses_pass() {
            base += PASS_EXTRA_DAYS;
        }
        match self.posture {
            // 慎重に: 低リスク・長旅（ADR-0026。加算日数は 2026-12-24 りひにー決定で +1日）
            TravelPosture::Cautious => base + CAUTIOUS_EXTRA_DAYS,
            TravelPosture::Normal => base,
            TravelPosture::Bold => base.saturating_sub(1).max(1),
        }
    }
}

/// 旅シミュレーションの進行フェーズ
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TravelPhase {
    /// 計画フェーズ Step 1: 移動先選択
    #[default]
    ChoosingDestination,
    /// 計画フェーズ Step 2: 移動姿勢選択
    ChoosingPosture,
    /// 計画フェーズ Step 3: 移動手段選択
    ChoosingTransport,
    /// 暗転ファストトラベル進行中（メッセージ送り待機）
    Traveling,
    /// 突発イベント発生中（選択肢・戦闘突入待機）
    EncounterEvent,
    /// 目的地到着完了
    Arrived,
}

/// 1日の旅程進行結果
#[derive(Debug, Clone)]
pub enum TravelStepOutcome {
    Continued {
        day: u32,
        total_days: u32,
        message: String,
    },
    EventOccurred {
        day: u32,
        total_days: u32,
        event: SuddenEventTriggered,
        message: String,
    },
    Arrived {
        total_days: u32,
        message: String,
    },
}

/// 旅シミュレーション管理ステート
#[derive(Clone, Debug)]
pub struct TravelSimulation {
    pub plan: TravelPlan,
    pub phase: TravelPhase,
    pub current_day: u32,
    pub total_days: u32,
    pub spawn_pos: Position,
    pub current_message: String,
    pub log_history: Vec<String>,
    pub pending_event: Option<SuddenEventTriggered>,
    /// 仲間候補イベントで出会った候補（`COMPANION_CANDIDATES` の添字）
    pub event_candidate: usize,
    /// 突発イベント起因の戦闘中かどうか。戦闘終了後に旅へ復帰するための目印（ADR-0026）
    pub awaiting_battle: bool,
    /// この旅で峠の山賊がもう現れたか
    pub pass_ambush_done: bool,
    /// 旅計画UIの選択中カーソル
    pub selected_index: usize,
}

impl Default for TravelSimulation {
    fn default() -> Self {
        Self::new(AreaId::Town, AreaId::Village, Position { x: 20, y: 5 })
    }
}

impl TravelStepOutcome {
    /// 進行結果の表示用メッセージ
    pub fn message(&self) -> &str {
        match self {
            TravelStepOutcome::Continued { message, .. }
            | TravelStepOutcome::EventOccurred { message, .. }
            | TravelStepOutcome::Arrived { message, .. } => message,
        }
    }
}

impl TravelSimulation {
    pub fn new(from_area: AreaId, destination: AreaId, spawn_pos: Position) -> Self {
        let plan = TravelPlan {
            from_area,
            destination,
            posture: TravelPosture::Normal,
            transport: TravelTransport::Foot,
        };
        let total_days = plan.calculate_total_days();
        Self {
            plan,
            phase: TravelPhase::ChoosingDestination,
            current_day: 0,
            total_days,
            spawn_pos,
            current_message: String::new(),
            log_history: Vec::new(),
            pending_event: None,
            event_candidate: 0,
            awaiting_battle: false,
            pass_ambush_done: false,
            selected_index: 0,
        }
    }

    /// 移動先の選択を行い、移動姿勢選択フェーズへ移行
    pub fn select_destination(&mut self, destination: AreaId, spawn_pos: Position) {
        self.plan.destination = destination;
        self.spawn_pos = spawn_pos;
        self.phase = TravelPhase::ChoosingPosture;
        self.selected_index = 0;
    }

    /// 移動姿勢の選択を行い、移動手段選択フェーズへ移行
    pub fn select_posture(&mut self, posture: TravelPosture) {
        self.plan.posture = posture;
        self.phase = TravelPhase::ChoosingTransport;
        self.selected_index = 0;
    }

    /// 移動手段の選択
    pub fn select_transport(&mut self, transport: TravelTransport) {
        self.plan.transport = transport;
    }

    /// 計画フェーズで1段階前に戻る。ChoosingDestination であれば false を返す
    pub fn back_phase(&mut self) -> bool {
        match self.phase {
            TravelPhase::ChoosingPosture => {
                self.phase = TravelPhase::ChoosingDestination;
                self.selected_index = 0;
                true
            }
            TravelPhase::ChoosingTransport => {
                self.phase = TravelPhase::ChoosingPosture;
                self.selected_index = 0;
                true
            }
            _ => false,
        }
    }

    /// 計画完了後、暗転旅程を開始する
    pub fn start_travel(&mut self) -> String {
        self.phase = TravelPhase::Traveling;
        self.current_day = 1;
        self.total_days = self.plan.calculate_total_days();
        self.log_history.clear();
        self.pending_event = None;
        self.awaiting_battle = false;
        self.pass_ambush_done = false;

        let msg = self.generate_day_scenery(1);
        self.current_message = msg.clone();
        self.log_history.push(msg.clone());
        msg
    }

    /// 1日進める
    pub fn advance_day<R: rand::Rng>(
        &mut self,
        registry: &SuddenEventRegistry,
        history: &mut SuddenEventHistory,
        rng: &mut R,
    ) -> TravelStepOutcome {
        // 峠向こうへ向かう旅は、中日に必ず山賊が出る（抽選より優先。帰り道は抽選のみ）
        let pass_day = self.plan.calculate_total_days().div_ceil(2);
        let triggered = if self.plan.destination == AreaId::PassCity
            && !self.pass_ambush_done
            && self.current_day >= pass_day
        {
            self.pass_ambush_done = true;
            Some(SuddenEventTriggered {
                id: "pass_ambush",
                category: SuddenEventCategory::Bandit,
                message: PASS_AMBUSH_MESSAGE,
            })
        } else {
            // 突発イベントの抽選
            try_trigger_sudden_event(registry, history, self.plan.encounter_probability(), rng)
        };

        if let Some(event) = triggered {
            let body = if event.category == SuddenEventCategory::PotentialCompanion {
                self.event_candidate = rng.gen_range(0..COMPANION_CANDIDATES.len());
                COMPANION_CANDIDATES[self.event_candidate].intro
            } else {
                event.message
            };
            let msg = format!(
                "【第{}日目】街道を進む一行に突発事態が発生！\n{}",
                self.current_day, body
            );
            self.phase = TravelPhase::EncounterEvent;
            self.pending_event = Some(event);
            self.current_message = msg.clone();
            self.log_history.push(msg.clone());
            return TravelStepOutcome::EventOccurred {
                day: self.current_day,
                total_days: self.total_days,
                event,
                message: msg,
            };
        }

        // イベントなしの場合
        if self.current_day >= self.total_days {
            self.phase = TravelPhase::Arrived;
            let msg = format!(
                "【到着】{}日間の旅路の末、{}に無事到着した！",
                self.total_days,
                self.plan.destination.name()
            );
            self.current_message = msg.clone();
            self.log_history.push(msg.clone());
            TravelStepOutcome::Arrived {
                total_days: self.total_days,
                message: msg,
            }
        } else {
            self.current_day += 1;
            let msg = self.generate_day_scenery(self.current_day);
            self.current_message = msg.clone();
            self.log_history.push(msg.clone());
            TravelStepOutcome::Continued {
                day: self.current_day,
                total_days: self.total_days,
                message: msg,
            }
        }
    }

    /// イベント解決後に旅程を再開する
    pub fn resolve_event_and_continue(&mut self) -> TravelStepOutcome {
        self.pending_event = None;
        self.awaiting_battle = false;
        if self.current_day >= self.total_days {
            self.phase = TravelPhase::Arrived;
            let msg = format!(
                "【到着】困難を乗り越え、{}に無事到着した！",
                self.plan.destination.name()
            );
            self.current_message = msg.clone();
            self.log_history.push(msg.clone());
            TravelStepOutcome::Arrived {
                total_days: self.total_days,
                message: msg,
            }
        } else {
            self.phase = TravelPhase::Traveling;
            self.current_day += 1;
            let msg = self.generate_day_scenery(self.current_day);
            self.current_message = msg.clone();
            self.log_history.push(msg.clone());
            TravelStepOutcome::Continued {
                day: self.current_day,
                total_days: self.total_days,
                message: msg,
            }
        }
    }

    /// 突発イベントの選択結果を旅に反映する（ADR-0004 追記）。
    ///
    /// 戦闘に入る結果なら戦闘待ちにして `None`（呼び出し側が戦闘へ遷移する）。
    /// 旅を続ける結果なら所要日数を加算して再開し、結果メッセージを先頭に付けた進行結果を返す。
    pub fn apply_event_resolution(
        &mut self,
        resolution: &EventResolution,
    ) -> Option<TravelStepOutcome> {
        if self.phase != TravelPhase::EncounterEvent {
            return None;
        }
        let extra_days = match &resolution.effect {
            EventEffect::StartBattle => {
                self.awaiting_battle = true;
                self.current_message = resolution.message.clone();
                self.log_history.push(resolution.message.clone());
                return None;
            }
            EventEffect::Continue { extra_days } => *extra_days,
            EventEffect::CompanionJoins { .. } => 0,
        };
        self.total_days += extra_days;
        let mut outcome = self.resolve_event_and_continue();
        let combined = format!("{}\n{}", resolution.message, outcome.message());
        match &mut outcome {
            TravelStepOutcome::Continued { message, .. }
            | TravelStepOutcome::EventOccurred { message, .. }
            | TravelStepOutcome::Arrived { message, .. } => *message = combined.clone(),
        }
        self.current_message = combined.clone();
        if let Some(last) = self.log_history.last_mut() {
            *last = combined;
        }
        Some(outcome)
    }

    /// 発生中のイベントが敵対的なら戦闘待ちにして true を返す（ADR-0026）。
    /// それ以外（イベント未発生・非敵対イベント）では何もせず false を返す。
    ///
    /// ゲーム本体の戦闘突入は [`Self::apply_event_resolution`]（`EventEffect::StartBattle`）が正。
    /// これは選択肢を経ずに戦闘待ちへ入るための近道で、現在はテスト（core・app）からのみ使う。
    pub fn begin_event_battle(&mut self) -> bool {
        let hostile = self.phase == TravelPhase::EncounterEvent
            && self
                .pending_event
                .is_some_and(|event| event.category.is_hostile());
        if hostile {
            self.awaiting_battle = true;
        }
        hostile
    }

    /// 戦闘終了（勝利・逃走）後に旅程を再開する（ADR-0026）。
    /// 旅の途中の戦闘でなければ None。
    pub fn finish_event_battle(&mut self) -> Option<TravelStepOutcome> {
        if !self.awaiting_battle {
            return None;
        }
        Some(self.resolve_event_and_continue())
    }

    /// 日数・移動手段に応じた情景メッセージを生成
    fn generate_day_scenery(&self, day: u32) -> String {
        let transport_prefix = match self.plan.transport {
            TravelTransport::Foot => "自らの足で歩みを進める。",
            TravelTransport::Horse => "軽快に馬を駆り、風を切って疾走する。",
            TravelTransport::Carriage => "荷車を引く馬車に揺られ、車輪がきしむ音が響く。",
        };

        if day == 1 {
            format!(
                "【第1日目】{}を出発し、{}へ向けて街道へ踏み出した。{}",
                self.plan.from_area.name(),
                self.plan.destination.name(),
                transport_prefix
            )
        } else if day >= self.total_days {
            format!(
                "【第{}日目】前方に目的地の集落がかすかに見えてきた。{}",
                day, transport_prefix
            )
        } else {
            let scenery = match day % 3 {
                0 => "遠くの山並みに黒い雲が立ち込め、冷たい小雨が降り始めた。",
                1 => "街道沿いの木立から鳥の群れが飛び立つ。穏やかな日差しが差し込む。",
                _ => "道端の苔むした古い道標を通り過ぎる。旅人の祈りの言葉が刻まれている。",
            };
            format!("【第{}日目】{} {}", day, scenery, transport_prefix)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event::{ReoccurrenceRule, SuddenEventCategory, SuddenEventDef};
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn test_pass_route_always_meets_bandits_once() {
        let empty = SuddenEventRegistry { events: Vec::new() };
        for transport in TravelTransport::ALL {
            for posture in TravelPosture::ALL {
                let mut sim = TravelSimulation {
                    plan: TravelPlan::new(AreaId::Town, AreaId::PassCity, posture, transport),
                    ..Default::default()
                };
                sim.start_travel();
                let mut history = SuddenEventHistory::default();
                let mut rng = StdRng::seed_from_u64(1);
                let mut ambushes = 0;
                while sim.phase != TravelPhase::Arrived {
                    let outcome = sim.advance_day(&empty, &mut history, &mut rng);
                    if let TravelStepOutcome::EventOccurred { event, .. } = outcome {
                        assert_eq!(event.id, "pass_ambush");
                        ambushes += 1;
                        assert!(sim.begin_event_battle());
                        sim.finish_event_battle().expect("旅へ復帰する");
                    }
                }
                assert_eq!(ambushes, 1, "{transport:?} {posture:?}");
            }
        }
    }

    #[test]
    fn test_pass_route_takes_longer_and_return_has_no_forced_ambush() {
        let plan = TravelPlan::new(
            AreaId::PassCity,
            AreaId::Town,
            TravelPosture::Normal,
            TravelTransport::Foot,
        );
        assert_eq!(plan.calculate_total_days(), 3 + PASS_EXTRA_DAYS);

        let mut sim = TravelSimulation {
            plan,
            ..Default::default()
        };
        sim.start_travel();
        let empty = SuddenEventRegistry { events: Vec::new() };
        let mut history = SuddenEventHistory::default();
        let mut rng = StdRng::seed_from_u64(1);
        while sim.phase != TravelPhase::Arrived {
            let outcome = sim.advance_day(&empty, &mut history, &mut rng);
            assert!(!matches!(outcome, TravelStepOutcome::EventOccurred { .. }));
        }
    }

    #[test]
    fn test_travel_simulation_phase_transitions() {
        let mut sim = TravelSimulation::new(AreaId::Town, AreaId::Village, Position { x: 5, y: 5 });
        assert_eq!(sim.phase, TravelPhase::ChoosingDestination);

        // Step 1: Destination
        sim.select_destination(AreaId::Village, Position { x: 20, y: 5 });
        assert_eq!(sim.phase, TravelPhase::ChoosingPosture);

        // Back to Destination
        assert!(sim.back_phase());
        assert_eq!(sim.phase, TravelPhase::ChoosingDestination);
        assert!(!sim.back_phase()); // Cannot go back further

        // Forward to Posture
        sim.select_destination(AreaId::Village, Position { x: 20, y: 5 });
        assert_eq!(sim.phase, TravelPhase::ChoosingPosture);

        // Step 2: Posture -> Transport
        sim.select_posture(TravelPosture::Bold);
        assert_eq!(sim.phase, TravelPhase::ChoosingTransport);
        assert_eq!(sim.plan.posture, TravelPosture::Bold);

        // Back to Posture
        assert!(sim.back_phase());
        assert_eq!(sim.phase, TravelPhase::ChoosingPosture);

        // Forward to Transport again
        sim.select_posture(TravelPosture::Normal);
        assert_eq!(sim.phase, TravelPhase::ChoosingTransport);

        // Step 3: Transport & Start
        sim.select_transport(TravelTransport::Carriage);
        assert_eq!(sim.plan.transport, TravelTransport::Carriage);
        let msg = sim.start_travel();
        assert_eq!(sim.phase, TravelPhase::Traveling);
        assert_eq!(sim.current_day, 1);
        assert_eq!(sim.total_days, 2);
        assert!(msg.contains("馬車"));
    }

    #[test]
    fn test_encounter_probability_applies_transport_multiplier() {
        let foot = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Normal,
            TravelTransport::Foot,
        );
        let horse = TravelPlan {
            transport: TravelTransport::Horse,
            ..foot.clone()
        };
        let carriage = TravelPlan {
            transport: TravelTransport::Carriage,
            ..foot.clone()
        };
        assert!((foot.encounter_probability() - 0.35).abs() < 1e-6);
        assert!(horse.encounter_probability() < foot.encounter_probability());
        assert!(carriage.encounter_probability() > foot.encounter_probability());
        let bold_carriage = TravelPlan {
            posture: TravelPosture::Bold,
            ..carriage
        };
        assert!(bold_carriage.encounter_probability() <= 1.0);
    }

    #[test]
    fn test_travel_plan_calculate_total_days() {
        // 徒歩 (base 3)
        let plan_foot_normal = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Normal,
            TravelTransport::Foot,
        );
        assert_eq!(plan_foot_normal.calculate_total_days(), 3);

        let plan_foot_bold = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Bold,
            TravelTransport::Foot,
        );
        assert_eq!(plan_foot_bold.calculate_total_days(), 2); // 1日短縮

        // 馬 (base 1)
        let plan_horse = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Normal,
            TravelTransport::Horse,
        );
        assert_eq!(plan_horse.calculate_total_days(), 1);

        // 馬車 (base 2)
        let plan_carriage = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Normal,
            TravelTransport::Carriage,
        );
        assert_eq!(plan_carriage.calculate_total_days(), 2);

        // 慎重に: +1日（2026-12-24 決定）
        let plan_cautious = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Cautious,
            TravelTransport::Carriage,
        );
        assert_eq!(plan_cautious.calculate_total_days(), 3);
    }

    #[test]
    fn test_travel_simulation_event_occurrence_and_resolution() {
        let mut sim =
            TravelSimulation::new(AreaId::Town, AreaId::Village, Position { x: 10, y: 10 });
        sim.plan.transport = TravelTransport::Horse; // 1日で到着
        sim.plan.posture = TravelPosture::Normal;

        sim.start_travel();
        assert_eq!(sim.current_day, 1);

        let registry = SuddenEventRegistry::travel_default();
        let mut history = SuddenEventHistory::default();
        let mut rng = StdRng::seed_from_u64(999); // seed 999 は検問イベントを引く

        let outcome = sim.advance_day(&registry, &mut history, &mut rng);
        match &outcome {
            TravelStepOutcome::EventOccurred { day, event, .. } => {
                assert_eq!(*day, 1);
                assert_eq!(event.id, "checkpoint");
                assert_eq!(sim.phase, TravelPhase::EncounterEvent);
            }
            other => panic!("Expected event, but got {:?}", other),
        }

        // イベント解決して旅程完了
        let resolve_outcome = sim.resolve_event_and_continue();
        match resolve_outcome {
            TravelStepOutcome::Arrived {
                total_days,
                message,
            } => {
                assert_eq!(total_days, 1);
                assert!(message.contains("到着"));
                assert_eq!(sim.phase, TravelPhase::Arrived);
            }
            other => panic!("Expected arrival after resolve, but got {:?}", other),
        }
    }

    #[test]
    fn security_multiplier_is_raid_over_baseline_with_cap() {
        assert_eq!(security_multiplier(10), 1.0);
        assert_eq!(security_multiplier(5), 0.5);
        assert_eq!(security_multiplier(15), 1.5);
        assert_eq!(security_multiplier(25), SECURITY_MULTIPLIER_MAX);
        assert_eq!(security_multiplier(0), 0.0);
    }

    #[test]
    fn encounter_probability_in_world_scales_and_clamps() {
        let plan = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Normal,
            TravelTransport::Foot,
        );
        // 基準の治安なら従来と同じ
        assert_eq!(plan.encounter_probability_in_world(10), plan.encounter_probability());
        assert!((plan.encounter_probability_in_world(20) - 0.7).abs() < 1e-6);
        let bold = TravelPlan::new(
            AreaId::Town,
            AreaId::Village,
            TravelPosture::Bold,
            TravelTransport::Carriage,
        );
        // 0.65 * 1.2 * 2.0 は 1.0 に丸める
        assert_eq!(bold.encounter_probability_in_world(25), 1.0);
    }

    #[test]
    fn carriage_trip_switches_to_foot_when_durability_runs_out() {
        // 十分な耐久度: 全行程を馬車で
        let t = carriage_trip(100, 5, 2);
        assert_eq!((t.carriage_days, t.foot_days, t.durability_after), (2, 0, 90));
        // 1日で壊れる（残り1日分は徒歩: 1 * 3 / 2 切り上げ = 2日）
        let t = carriage_trip(8, 10, 2);
        assert_eq!((t.carriage_days, t.foot_days, t.durability_after), (1, 2, 0));
        // 既に0: 全行程が徒歩（2日分 → 3日）
        let t = carriage_trip(0, 5, 2);
        assert_eq!((t.carriage_days, t.foot_days, t.durability_after), (0, 3, 0));
        // 減衰0は壊れない
        let t = carriage_trip(0, 0, 2);
        assert_eq!((t.carriage_days, t.foot_days), (2, 0));
        assert_eq!(t.total_days(), 2);
    }

    #[test]
    fn test_travel_simulation_without_event_arrives() {
        let mut sim =
            TravelSimulation::new(AreaId::Town, AreaId::Village, Position { x: 10, y: 10 });
        sim.plan.transport = TravelTransport::Horse; // 1日で到着
        sim.plan.posture = TravelPosture::Normal;

        sim.start_travel();

        // 空のレジストリ（イベントなし）
        let empty_registry = SuddenEventRegistry { events: Vec::new() };
        let mut history = SuddenEventHistory::default();
        let mut rng = StdRng::seed_from_u64(1);

        let outcome = sim.advance_day(&empty_registry, &mut history, &mut rng);
        match outcome {
            TravelStepOutcome::Arrived {
                total_days,
                message,
            } => {
                assert_eq!(total_days, 1);
                assert!(message.contains("到着"));
                assert_eq!(sim.phase, TravelPhase::Arrived);
            }
            other => panic!("Expected arrival, but got {:?}", other),
        }
    }

    /// 指定カテゴリのイベントが発生中の状態を作る
    fn sim_with_event(
        category: SuddenEventCategory,
        transport: TravelTransport,
    ) -> TravelSimulation {
        let mut sim = TravelSimulation::default();
        sim.plan.transport = transport;
        sim.start_travel();
        sim.plan.posture = TravelPosture::Bold;
        let registry = SuddenEventRegistry {
            events: vec![SuddenEventDef {
                id: "test_event",
                category,
                weight: 1.0,
                rule: ReoccurrenceRule::Unlimited,
                message: "テストイベント",
            }],
        };
        let mut history = SuddenEventHistory::default();
        let mut rng = StdRng::seed_from_u64(1);
        while sim.pending_event.is_none() {
            // イベントが出るまで、毎回1日目の旅行中へ巻き戻して抽選する
            sim.phase = TravelPhase::Traveling;
            sim.current_day = 1;
            sim.advance_day(&registry, &mut history, &mut rng);
        }
        assert_eq!(sim.phase, TravelPhase::EncounterEvent);
        sim
    }

    #[test]
    fn test_hostile_event_battle_resumes_travel() {
        for category in [SuddenEventCategory::Bandit, SuddenEventCategory::WildAnimal] {
            let mut sim = sim_with_event(category, TravelTransport::Foot);
            assert!(sim.finish_event_battle().is_none()); // 戦闘開始前は何もしない
            assert!(sim.begin_event_battle());
            assert!(sim.awaiting_battle);

            let outcome = sim.finish_event_battle().expect("旅へ復帰する");
            assert!(matches!(
                outcome,
                TravelStepOutcome::Continued { day: 2, .. }
            ));
            assert!(outcome.message().contains("第2日目"));
            assert_eq!(sim.phase, TravelPhase::Traveling);
            assert!(!sim.awaiting_battle);
            assert!(sim.pending_event.is_none());
        }
    }

    #[test]
    fn test_battle_on_last_day_arrives_after_battle() {
        let mut sim = sim_with_event(SuddenEventCategory::Bandit, TravelTransport::Horse);
        assert!(sim.begin_event_battle());
        let outcome = sim.finish_event_battle().expect("旅へ復帰する");
        assert!(matches!(outcome, TravelStepOutcome::Arrived { .. }));
        assert_eq!(sim.phase, TravelPhase::Arrived);
    }

    #[test]
    fn test_non_hostile_events_do_not_start_battle() {
        for category in [
            SuddenEventCategory::PotentialCompanion,
            SuddenEventCategory::DyingTraveler,
            SuddenEventCategory::Checkpoint,
            SuddenEventCategory::WeatherShift,
        ] {
            let mut sim = sim_with_event(category, TravelTransport::Foot);
            assert!(!sim.begin_event_battle());
            assert!(!sim.awaiting_battle);
            assert_eq!(sim.phase, TravelPhase::EncounterEvent);
        }
    }

    #[test]
    fn test_event_resolution_adds_days_and_prefixes_message() {
        let mut sim = sim_with_event(SuddenEventCategory::WeatherShift, TravelTransport::Foot);
        let before = sim.total_days;
        let res = EventResolution {
            message: "雨宿り".into(),
            effect: EventEffect::Continue { extra_days: 1 },
        };
        let outcome = sim.apply_event_resolution(&res).expect("旅を続ける");
        assert_eq!(sim.total_days, before + 1);
        assert_eq!(sim.phase, TravelPhase::Traveling);
        assert!(sim.pending_event.is_none());
        assert!(outcome.message().starts_with("雨宿り\n"));
    }

    #[test]
    fn test_event_resolution_on_last_day_with_delay_keeps_traveling() {
        let mut sim = sim_with_event(SuddenEventCategory::WeatherShift, TravelTransport::Horse);
        // 馬は1日旅。最終日に遅延が入ると到着せず旅が続く
        assert_eq!(sim.current_day, sim.total_days);
        let res = EventResolution {
            message: "足止め".into(),
            effect: EventEffect::Continue { extra_days: 1 },
        };
        let outcome = sim.apply_event_resolution(&res).unwrap();
        assert!(matches!(outcome, TravelStepOutcome::Continued { day: 2, total_days: 2, .. }));
    }

    #[test]
    fn test_event_resolution_battle_waits_for_battle() {
        let mut sim = sim_with_event(SuddenEventCategory::Bandit, TravelTransport::Foot);
        let res = EventResolution {
            message: "決裂".into(),
            effect: EventEffect::StartBattle,
        };
        assert!(sim.apply_event_resolution(&res).is_none());
        assert!(sim.awaiting_battle);
        assert_eq!(sim.phase, TravelPhase::EncounterEvent);
        assert!(sim.finish_event_battle().is_some());
    }

    #[test]
    fn test_companion_event_message_uses_candidate_intro() {
        let sim = sim_with_event(SuddenEventCategory::PotentialCompanion, TravelTransport::Foot);
        let intro = COMPANION_CANDIDATES[sim.event_candidate].intro;
        assert!(sim.current_message.contains(intro));
    }
}
