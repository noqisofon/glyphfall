use super::{BattlePhase, BattleStateRes};
use crate::party::{PartyCommand, PlayerBattleAction};
use crate::{
    AppMode, PartyStateRes, PlayerInventoryRes, PlayerResourceRes, ShowMessage, TownStateRes,
    TravelState, DEBUG_KEYS,
};
use bevy::prelude::*;
use glyphfall_core::party::{PartyMember, PlayerInventory, PlayerSkills};

/// 戦闘中「どうぐ」で使う回復アイテム名
const HERB_ITEM: &str = "やくそう";
use rand::thread_rng;

fn next_alive_member(members: &[PartyMember], start_idx: usize) -> Option<usize> {
    (start_idx..members.len()).find(|&i| members[i].hp > 0)
}

/// 戦闘終了（勝利・逃走）時の復帰先を決める。
/// 旅の途中の戦闘なら暗転旅画面へ（ADR-0026）、それ以外は探索へ戻る。
fn leave_battle(
    mode: &mut AppMode,
    travel: &mut TravelState,
    result: String,
    explore_message: String,
    msg_events: &mut EventWriter<ShowMessage>,
) {
    if let Some(outcome) = travel
        .sim
        .as_mut()
        .and_then(|sim| sim.finish_event_battle())
    {
        travel.step_timer.reset();
        *mode = AppMode::Travel;
        msg_events.send(ShowMessage(format!("{}\n{}", result, outcome.message())));
    } else {
        *mode = AppMode::Town;
        msg_events.send(ShowMessage(format!("{}{}", result, explore_message)));
    }
}

fn start_turn_resolution(
    battle: &mut BattleStateRes,
    members: &mut [PartyMember],
    inv: &mut PlayerInventory,
    skills: &PlayerSkills,
    rng: &mut impl rand::Rng,
    msg_events: &mut EventWriter<ShowMessage>,
) {
    battle.build_turn_resolution(members, skills, rng);
    // やくそうは、ターンが確定して解決に入る時点で消費する。
    // 選択時に消費すると、仲間の指示選択で[Esc]で戻った場合に草だけ失われてしまう。
    if battle.player_action == Some(PlayerBattleAction::UseItem) {
        inv.remove_item(HERB_ITEM);
    }
    battle.apply_step_effects(0, members);
    if let Some(first_step) = battle.turn_steps.first() {
        let step_msg = first_step.message.clone();
        let is_defeated = first_step.monster_defeated;
        if is_defeated {
            msg_events.send(ShowMessage(format!(
                "【ターン開始！】\n\n{}\n魔物をたおした！([Space]で探索へ復帰)",
                step_msg
            )));
        } else {
            msg_events.send(ShowMessage(format!(
                "【ターン開始！】\n\n{}\n([Space]で次へ)",
                step_msg
            )));
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn handle_battle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<AppMode>,
    mut party: ResMut<PartyStateRes>,
    mut inv: ResMut<PlayerInventoryRes>,
    player: Res<PlayerResourceRes>,
    mut battle: ResMut<BattleStateRes>,
    mut town: ResMut<TownStateRes>,
    mut travel: ResMut<TravelState>,
    mut msg_events: EventWriter<ShowMessage>,
) {
    let mut rng = thread_rng();

    // [B]: 戦闘離脱（デバッグビルド限定）。敗北画面の [B] は下の Defeat アームで
    // 全快・宿屋帰還として処理するため、ここでは横取りしない。
    let is_defeat = matches!(battle.phase, BattlePhase::Defeat);
    if DEBUG_KEYS && !is_defeat && keyboard.just_pressed(KeyCode::KeyB) {
        town.last_encounter_pos = None;
        battle.reset_turn_commands(party.members.len());
        let area_name = town.current_area.name();
        leave_battle(
            &mut mode,
            &mut travel,
            "戦闘を離脱した。".into(),
            format!("\n{}へ戻った。\n[WASD]で歩き回れる。", area_name),
            &mut msg_events,
        );
        return;
    }

    // [N]: モンスター切り替え（デバッグビルド限定）
    if DEBUG_KEYS && keyboard.just_pressed(KeyCode::KeyN) {
        battle.next_monster(party.members.len());
        let mon = battle.current_monster();
        msg_events.send(ShowMessage(format!(
            "あらたな　魔物【{}】が　あらわれた！\nあなたの行動を選択してください。",
            mon.name
        )));
        return;
    }

    match battle.phase.clone() {
        BattlePhase::CommandInput { member_cursor } => {
            if member_cursor == 0 {
                // あなたの行動選択
                let chosen = if keyboard.just_pressed(KeyCode::Digit1) {
                    Some(PlayerBattleAction::Attack)
                } else if keyboard.just_pressed(KeyCode::Digit2) {
                    Some(PlayerBattleAction::Defend)
                } else if keyboard.just_pressed(KeyCode::Digit3) {
                    if inv.has_item(HERB_ITEM) {
                        Some(PlayerBattleAction::UseItem)
                    } else {
                        msg_events.send(ShowMessage(
                            "やくそうを持っていません！\n別の行動を選択してください。".into(),
                        ));
                        None
                    }
                } else if keyboard.just_pressed(KeyCode::Digit4) {
                    Some(PlayerBattleAction::Diagnose)
                } else if keyboard.just_pressed(KeyCode::Digit5) {
                    Some(PlayerBattleAction::Flee)
                } else {
                    None
                };

                if let Some(action) = chosen {
                    battle.player_action = Some(action);
                    if let Some(next_idx) = next_alive_member(&party.members, 1) {
                        battle.phase = BattlePhase::CommandInput {
                            member_cursor: next_idx,
                        };
                        let next_name = &party.members[next_idx].name;
                        msg_events.send(ShowMessage(format!(
                            "あなた:「{}」を選択した。\n続いて、{} への指示を選択してください。",
                            action.name(),
                            next_name
                        )));
                    } else {
                        // 生存している仲間がいない場合、全員の指示決定としてターン解決を実行
                        start_turn_resolution(
                            &mut battle,
                            &mut party.members,
                            &mut inv,
                            &player.skills,
                            &mut rng,
                            &mut msg_events,
                        );
                    }
                }
            } else if member_cursor < party.members.len() {
                // 仲間への指示選択
                let chosen = if keyboard.just_pressed(KeyCode::Digit1) {
                    Some(PartyCommand::Attack)
                } else if keyboard.just_pressed(KeyCode::Digit2) {
                    Some(PartyCommand::Defend)
                } else if keyboard.just_pressed(KeyCode::Digit3) {
                    Some(PartyCommand::DesperateAttack)
                } else if keyboard.just_pressed(KeyCode::Digit4) {
                    Some(PartyCommand::CastSpell)
                } else {
                    None
                };

                if let Some(cmd) = chosen {
                    battle.set_party_command(member_cursor, cmd);
                    let current_name = party.members[member_cursor].name.clone();

                    if let Some(next_idx) = next_alive_member(&party.members, member_cursor + 1) {
                        battle.phase = BattlePhase::CommandInput {
                            member_cursor: next_idx,
                        };
                        let next_name = &party.members[next_idx].name;
                        msg_events.send(ShowMessage(format!(
                            "{}:「{}」を指示した。\n続いて、{} への指示を選択してください。",
                            current_name,
                            cmd.name(),
                            next_name
                        )));
                    } else {
                        // 全員の指示が決定！ターン解決を実行
                        start_turn_resolution(
                            &mut battle,
                            &mut party.members,
                            &mut inv,
                            &player.skills,
                            &mut rng,
                            &mut msg_events,
                        );
                    }
                } else if keyboard.just_pressed(KeyCode::Escape) {
                    // 1つ前の生存メンバーに戻る
                    let prev_idx = (0..member_cursor)
                        .rev()
                        .find(|&i| i == 0 || party.members[i].hp > 0)
                        .unwrap_or(0);
                    battle.phase = BattlePhase::CommandInput {
                        member_cursor: prev_idx,
                    };
                    let name = &party.members[prev_idx].name;
                    msg_events.send(ShowMessage(format!("{} の行動選択に戻りました。", name)));
                }
            }
        }
        BattlePhase::TurnResolving { step_cursor } => {
            if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::Enter) {
                let current_step = &battle.turn_steps[step_cursor];
                if current_step.monster_defeated {
                    let mon_name = battle.current_monster().name.clone();
                    battle.next_monster(party.members.len());
                    town.clear_defeated_monster();
                    let area_name = town.current_area.name();
                    leave_battle(
                        &mut mode,
                        &mut travel,
                        format!("魔物【{}】を撃破した！", mon_name),
                        format!(
                            "\n戦闘に勝利し、{}の探索に戻った。\n[WASD]で歩き回れる。",
                            area_name
                        ),
                        &mut msg_events,
                    );
                    return;
                }
                if current_step.player_defeated {
                    battle.phase = BattlePhase::Defeat;
                    msg_events.send(ShowMessage(
                        "あなた（一般人）は力尽きてしまった……！\nパーティは壊滅した。\n[Space] または [B] で宿屋へ戻る。".into(),
                    ));
                    return;
                }
                if current_step.flee_success {
                    town.last_encounter_pos = None;
                    battle.reset_turn_commands(party.members.len());
                    let area_name = town.current_area.name();
                    leave_battle(
                        &mut mode,
                        &mut travel,
                        "脱出に成功した！".into(),
                        format!("\n{}の安全な場所へ逃げ戻った。", area_name),
                        &mut msg_events,
                    );
                    return;
                }

                let next_cursor = step_cursor + 1;
                if next_cursor < battle.turn_steps.len() {
                    battle.phase = BattlePhase::TurnResolving {
                        step_cursor: next_cursor,
                    };
                    battle.apply_step_effects(next_cursor, &mut party.members);
                    let step_msg = battle.turn_steps[next_cursor].message.clone();
                    let is_defeated = battle.turn_steps[next_cursor].monster_defeated;
                    if is_defeated {
                        msg_events.send(ShowMessage(format!(
                            "{}\n魔物をたおした！([Space]で探索へ復帰)",
                            step_msg
                        )));
                    } else {
                        msg_events.send(ShowMessage(format!("{}\n([Space]で次へ)", step_msg)));
                    }
                } else {
                    // 全ステップ再生完了
                    if battle.current_monster().is_dead() {
                        let mon_name = battle.current_monster().name.clone();
                        battle.next_monster(party.members.len());
                        town.clear_defeated_monster();
                        let area_name = town.current_area.name();
                        leave_battle(
                            &mut mode,
                            &mut travel,
                            format!("魔物【{}】を撃破した！", mon_name),
                            format!(
                                "\n戦闘に勝利し、{}の探索に戻った。\n[WASD]で歩き回れる。",
                                area_name
                            ),
                            &mut msg_events,
                        );
                    } else if party.members[0].hp <= 0 {
                        battle.phase = BattlePhase::Defeat;
                        msg_events.send(ShowMessage(
                            "あなた（一般人）は力尽きてしまった……！\nパーティは壊滅した。\n[Space] または [B] で宿屋へ戻る。".into(),
                        ));
                    } else {
                        // 次のターンへ
                        battle.reset_turn_commands(party.members.len());
                        msg_events.send(ShowMessage(
                            "次のターン！ あなたの行動を選択してください。".into(),
                        ));
                    }
                }
            }
        }
        BattlePhase::Defeat => {
            if keyboard.just_pressed(KeyCode::Space)
                || keyboard.just_pressed(KeyCode::Enter)
                || keyboard.just_pressed(KeyCode::KeyB)
            {
                // 宿屋で全員全快して街へ戻る
                for m in &mut party.members {
                    m.hp = m.max_hp;
                    m.mp = m.max_mp;
                }
                town.last_encounter_pos = None;
                // 旅の途中で敗れた場合、その旅は打ち切る
                travel.sim = None;
                // 王都アルカンの宿屋前 (3, 4) に帰還
                town.switch_area(
                    crate::AreaId::Town,
                    crate::Position { x: 3, y: 4 },
                    &mut rng,
                );
                *mode = AppMode::Town;
                battle.reset_turn_commands(party.members.len());
                msg_events.send(ShowMessage(
                    "教会の神父に助け出され、王都の宿屋で目覚めた……\n（HP/MP全回復）".into(),
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle::{create_default_monsters, BattleState};
    use crate::party::PartyState;
    use crate::town::TownState;
    use glyphfall_core::party::{PlayerInventory, PlayerResource};

    fn defeat_app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.insert_resource(AppMode::Battle);
        app.insert_resource(TownStateRes {
            state: TownState::new(),
            texture_handle: Handle::default(),
        });
        app.insert_resource(PlayerInventoryRes(PlayerInventory::default()));
        app.insert_resource(PartyStateRes(PartyState {
            selected_index: 0,
            debug_mode: false,
            members: vec![PartyMember::new_player("テスト旅人").with_stats(20, 0)],
        }));
        app.insert_resource(PlayerResourceRes(PlayerResource {
            skills: PlayerSkills::default(),
        }));
        let mut battle = BattleState::new(create_default_monsters());
        battle.phase = BattlePhase::Defeat;
        app.insert_resource(BattleStateRes(battle));
        app.insert_resource(TravelState::default());
        app.world_mut().resource_mut::<PartyStateRes>().members[0].hp = 0;
        app.add_event::<ShowMessage>();
        app.add_event::<crate::ui::ShowMessageQueue>();
        app.add_systems(Update, handle_battle_input);
        app
    }

    fn press(app: &mut App, key: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(key);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
    }

    /// 敗北画面の [B] / [Space] は「宿屋で全快して街へ戻る」処理になること
    /// （以前は [B] が先に離脱処理へ横取りされ、HP 0 のまま探索へ戻っていた）。
    #[test]
    fn defeat_screen_keys_revive_party_at_inn() {
        for key in [KeyCode::KeyB, KeyCode::Space, KeyCode::Enter] {
            let mut app = defeat_app();
            press(&mut app, key);

            let party = app.world().resource::<PartyStateRes>();
            assert_eq!(party.members[0].hp, party.members[0].max_hp, "{key:?}");
            assert_eq!(*app.world().resource::<AppMode>(), AppMode::Town, "{key:?}");
            assert_eq!(
                app.world().resource::<BattleStateRes>().phase,
                BattlePhase::CommandInput { member_cursor: 0 },
                "{key:?}"
            );
        }
    }

    fn command_app() -> App {
        let mut app = defeat_app();
        {
            let mut party = app.world_mut().resource_mut::<PartyStateRes>();
            party.members[0].hp = 20;
            party
                .members
                .push(PartyMember::new_player("仲間").with_stats(20, 0));
        }
        app.world_mut().resource_mut::<BattleStateRes>().phase =
            BattlePhase::CommandInput { member_cursor: 0 };
        app.world_mut()
            .resource_mut::<BattleStateRes>()
            .reset_turn_commands(2);
        app.world_mut().resource_mut::<PlayerInventoryRes>().0 = PlayerInventory {
            items: vec!["やくそう".into()],
            ..Default::default()
        };
        app
    }

    fn herbs(app: &App) -> usize {
        app.world()
            .resource::<PlayerInventoryRes>()
            .items
            .iter()
            .filter(|i| i.as_str() == "やくそう")
            .count()
    }

    /// 「どうぐ」を選んだだけでは草は減らず、仲間の指示選択で[Esc]戻りしても失われない。
    /// ターン解決に入った時点で初めて1個消費される。
    #[test]
    fn herb_is_consumed_when_turn_resolves_not_when_selected() {
        let mut app = command_app();

        press(&mut app, KeyCode::Digit3); // どうぐ
        assert_eq!(herbs(&app), 1, "選択しただけでは消費されない");

        press(&mut app, KeyCode::Escape); // 主人公の選択に戻る
        assert_eq!(herbs(&app), 1, "戻っても草は失われない");

        press(&mut app, KeyCode::Digit3); // 改めてどうぐ
        press(&mut app, KeyCode::Digit1); // 仲間: たたかう → ターン解決
        assert!(matches!(
            app.world().resource::<BattleStateRes>().phase,
            BattlePhase::TurnResolving { .. }
        ));
        assert_eq!(herbs(&app), 0, "ターン解決で1個消費される");
    }

    /// 別の行動に切り替えてターンを解決した場合は、草は消費されない。
    #[test]
    fn herb_is_kept_when_another_action_is_chosen() {
        let mut app = command_app();

        press(&mut app, KeyCode::Digit3);
        press(&mut app, KeyCode::Escape);
        press(&mut app, KeyCode::Digit2); // みをまもる
        press(&mut app, KeyCode::Digit1); // 仲間: たたかう → ターン解決
        assert_eq!(herbs(&app), 1);
    }

    /// 旅の途中の戦闘中の状態を作る
    fn travel_battle_app() -> App {
        use crate::event::SuddenEventCategory;
        use crate::town::{TravelPhase, TravelSimulation};
        use glyphfall_core::event::SuddenEventTriggered;

        let mut app = command_app();
        let mut sim = TravelSimulation::default();
        sim.start_travel();
        sim.phase = TravelPhase::EncounterEvent;
        sim.pending_event = Some(SuddenEventTriggered {
            id: "test",
            category: SuddenEventCategory::Bandit,
            message: "山賊",
        });
        assert!(sim.begin_event_battle());
        app.world_mut().resource_mut::<TravelState>().sim = Some(sim);
        app
    }

    /// 旅の途中の戦闘に勝つと、暗転旅画面へ復帰する（ADR-0026）。
    #[test]
    fn victory_during_travel_returns_to_travel() {
        use crate::town::TravelPhase;

        let mut app = travel_battle_app();
        {
            let mut battle = app.world_mut().resource_mut::<BattleStateRes>();
            let hp = battle.current_monster().max_hp;
            battle.current_monster_mut().take_damage(hp);
            battle.turn_steps = vec![glyphfall_core::battle::BattleStep {
                message: "とどめ".into(),
                monster_damage: None,
                member_damage: None,
                member_heal: None,
                monster_defeated: true,
                player_defeated: false,
                flee_success: false,
            }];
            battle.phase = BattlePhase::TurnResolving { step_cursor: 0 };
        }
        press(&mut app, KeyCode::Space);

        assert_eq!(*app.world().resource::<AppMode>(), AppMode::Travel);
        let sim = app.world().resource::<TravelState>().sim.as_ref().unwrap();
        assert_eq!(sim.phase, TravelPhase::Traveling);
        assert_eq!(sim.current_day, 2);
    }

    /// 旅の途中で敗北した場合は旅を打ち切り、宿屋へ戻る。
    #[test]
    fn defeat_during_travel_abandons_journey() {
        let mut app = travel_battle_app();
        app.world_mut().resource_mut::<BattleStateRes>().phase = BattlePhase::Defeat;
        press(&mut app, KeyCode::Space);

        assert_eq!(*app.world().resource::<AppMode>(), AppMode::Town);
        assert!(app.world().resource::<TravelState>().sim.is_none());
    }
}
