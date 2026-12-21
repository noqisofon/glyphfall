pub mod animation;
pub mod box_chars;
pub mod message_queue;
pub mod scanline;
pub mod view;

pub use animation::*;
pub use box_chars::{BoxPart, BoxStyle};
pub use message_queue::{
    advance_message_queue, continue_mark_system, message_unlocked, MessageQueue, ShowMessageQueue,
};
pub use view::*;

use crate::{
    battle::{BattleState, BattleStateRes},
    flow::NewGameConfig,
    party::{PartyState, PartyStateRes, PlayerInventory, PlayerInventoryRes},
    town::{TownState, TownStateRes},
    AppMode, CommandMenuState, TravelState, ActiveDialogue,
};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use view::{format_left_window, format_right_window, format_status_header};

// ターミナル風パレット
pub mod palette {
    use bevy::prelude::Color;
    pub const BG: Color = Color::srgb(0.02, 0.02, 0.02);
    pub const FRAME: Color = Color::srgb(0.15, 0.85, 0.35);
    pub const TEXT: Color = Color::srgb(0.55, 1.0, 0.65);
    pub const TEXT_HIGHLIGHT: Color = Color::srgb(1.0, 0.9, 0.3);
    pub const DAMAGE: Color = Color::srgb(1.0, 0.25, 0.25);
}

// フォント設定
pub const FONT_PATH: &str = box_chars::BIZIN_FONT_PATH;
pub const CELL_PX: f32 = 19.5;

/// 現在選ばれている枠の罫線の種類（[F2]で切り替え）。
#[derive(Resource, Clone, Copy, Debug, Default)]
pub struct BoxStyleRes(pub BoxStyle);

/// 枠を構成する1セル。罫線の種類が変わったら字形を差し替える。
#[derive(Component, Clone, Copy, Debug)]
pub struct BoxBorderCell(pub BoxPart);

#[derive(Component)]
pub struct TypewriterMessage {
    pub full_text: String,
    pub shown_chars: usize,
    pub timer: Timer,
}

#[derive(Component, Default)]
pub struct LeftWindowTextNode;

#[derive(Component)]
pub struct MessageTextNode;

/// メッセージ本文と同じグリッドセルに重ねて描画する下線オーバーレイ（ADR-0012）。
#[derive(Component, Default)]
pub struct MessageUnderlineNode;

/// 「おぼえる」候補選択中、カーソルが指す対象語だけを重ね書きしてハイライト色に変えるオーバーレイ（ADR-0012）。
#[derive(Component, Default)]
pub struct MessageHighlightNode;

#[derive(Component, Default)]
pub struct RightWindowTextNode;

#[derive(Component)]
pub struct StatusHeaderNode;

#[derive(Component)]
pub struct TownMapImageNode;

#[derive(Component)]
pub struct BattleMonsterTextNode;

#[derive(Component)]
pub struct TravelSimulationTextNode;

#[derive(Component)]
pub struct TriSplitRowNode;

#[derive(Component)]
pub struct DualSplitRowNode;

#[derive(Component)]
pub struct PlayingRoot;

#[derive(SystemParam)]
pub struct PlayingScreenParams<'w> {
    pub party: Res<'w, PartyStateRes>,
    pub town_mode: Res<'w, AppMode>,
    pub inv: Res<'w, PlayerInventoryRes>,
    pub battle: Res<'w, BattleStateRes>,
    pub town: Res<'w, TownStateRes>,
    pub new_game: Res<'w, NewGameConfig>,
}

/// `AppScreen::Playing`突入時に呼ばれるゲーム画面のセットアップ。
/// 街（`TownStateRes`）は前段の生成待機画面（`flow::setup_generating_screen`）で
/// 既に作られているため、ここでは既存のリソースを読むだけでよい。
pub fn setup_playing_screen(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    params: PlayingScreenParams,
) {
    let font = asset_server.load(FONT_PATH);

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                ..default()
            },
            PlayingRoot,
        ))
        .with_children(|root| {
            // 上部：ステータス＆操作ガイドウィンドウ (4行)
            spawn_status_window(
                root,
                font.clone(),
                &params.party,
                *params.town_mode,
                &params.town,
                &params.inv,
            );

            // 中央：ドット絵街マップ or 敵モンスターのウィンドウ (9行)
            spawn_center_window(root, font.clone(), &params.town);

            // 下部：ADR-0002準拠 三分割ウィンドウ
            spawn_tri_split_window(
                root,
                font.clone(),
                &params.inv,
                &params.battle,
                &params.party,
                &format!(
                    "【{}／王都アルカン 商業区】\n夜の冷たい風が石畳を抜けていく。[Z]キーでコマンドを開き、話したい相手や調べたい対象の方向を選ぼう。",
                    params.new_game.world_name
                ),
            );
        });
}

pub fn spawn_status_window(
    parent: &mut ChildBuilder,
    font: Handle<Font>,
    party: &PartyState,
    mode: AppMode,
    town: &TownState,
    inv: &PlayerInventory,
) {
    let inner_cols = 46;
    let inner_rows = 4;
    let outer_cols = inner_cols + 2;
    let outer_rows = inner_rows + 2;

    parent
        .spawn(Node {
            display: Display::Grid,
            grid_template_columns: vec![RepeatedGridTrack::px(outer_cols as u16, CELL_PX)],
            grid_template_rows: vec![RepeatedGridTrack::px(outer_rows as u16, CELL_PX)],
            ..default()
        })
        .with_children(|grid| {
            spawn_box_border(grid, font.clone(), outer_cols, outer_rows);

            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                Text::new(format_status_header(
                    party,
                    mode,
                    town,
                    inv,
                    &None,
                    &CommandMenuState::default(),
                    &TravelState::default(),
                )),
                TextFont {
                    font,
                    font_size: CELL_PX * 0.82,
                    ..default()
                },
                TextColor(palette::TEXT_HIGHLIGHT),
                StatusHeaderNode,
            ));
        });
}

pub fn spawn_center_window(parent: &mut ChildBuilder, font: Handle<Font>, town: &TownStateRes) {
    let inner_cols = 46;
    let inner_rows = 13;
    let outer_cols = inner_cols + 2;
    let outer_rows = inner_rows + 2;

    parent
        .spawn(Node {
            display: Display::Grid,
            grid_template_columns: vec![RepeatedGridTrack::px(outer_cols as u16, CELL_PX)],
            grid_template_rows: vec![RepeatedGridTrack::px(outer_rows as u16, CELL_PX)],
            ..default()
        })
        .with_children(|grid| {
            spawn_box_border(grid, font.clone(), outer_cols, outer_rows);

            // ドット絵街マップ描画ノード（枠の内側 828×234px に完全フィット）
            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    display: Display::Flex,
                    ..default()
                },
                ImageNode::new(town.texture_handle.clone()),
                TownMapImageNode,
            ));

            // 戦闘モンスター描画ノード（初期は非表示）
            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(4.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    display: Display::None,
                    ..default()
                },
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: CELL_PX * 0.85,
                    ..default()
                },
                TextColor(palette::TEXT),
                BattleMonsterTextNode,
            ));

            // 街道旅シミュレーション描画ノード（初期は非表示、中央暗転＆テキスト表示）
            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(10.0)),
                    display: Display::None,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Text::new(""),
                TextFont {
                    font,
                    font_size: CELL_PX * 0.82,
                    ..default()
                },
                TextColor(palette::TEXT),
                TravelSimulationTextNode,
            ));
        });
}

pub fn spawn_tri_split_window(
    parent: &mut ChildBuilder,
    font: Handle<Font>,
    inv: &PlayerInventory,
    battle: &BattleState,
    party: &PartyState,
    default_msg: &str,
) {
    let total_width = (15 + 22 + 11) as f32 * CELL_PX; // 48列 = 936.0 px (at 19.5)

    parent
        .spawn(Node {
            width: Val::Px(total_width),
            ..default()
        })
        .with_children(|wrapper| {
            // 3分割レイアウト行（多段階対話・探索・戦闘・旅など）
            wrapper
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::FlexStart,
                        display: Display::Flex,
                        ..default()
                    },
                    TriSplitRowNode,
                ))
                .with_children(|row| {
                    // 左ウィンドウ: 13列 + 枠2列 = 15列 (292.5px)
                    spawn_sub_window::<LeftWindowTextNode>(
                        row,
                        font.clone(),
                        13,
                        5,
                        &format_left_window(
                            AppMode::Town,
                            inv,
                            &None,
                            &CommandMenuState::default(),
                            crate::town::TargetKind::Nothing,
                            &TravelState::default(),
                            battle,
                            party,
                        ),
                    );

                    // 中央メッセージウィンドウ: 20列 + 枠2列 = 22列 (429px)
                    spawn_sub_message_window(row, font.clone(), 20, 5, default_msg);

                    // 右行動ウィンドウ: 9列 + 枠2列 = 11列 (214.5px)
                    spawn_sub_window::<RightWindowTextNode>(
                        row,
                        font.clone(),
                        9,
                        5,
                        &format_right_window(AppMode::Town, &None, &CommandMenuState::default(), battle),
                    );
                });

            // 2分割レイアウト行（宿屋などの単純二択・結果表示用：左中央結合 37列 + 右行動 11列）
            wrapper
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::FlexStart,
                        display: Display::None,
                        ..default()
                    },
                    DualSplitRowNode,
                ))
                .with_children(|row| {
                    // 左・中央結合メッセージウィンドウ: 35列 + 枠2列 = 37列 (721.5px)
                    spawn_sub_message_window(row, font.clone(), 35, 5, default_msg);

                    // 右行動ウィンドウ: 9列 + 枠2列 = 11列 (214.5px)
                    spawn_sub_window::<RightWindowTextNode>(
                        row,
                        font.clone(),
                        9,
                        5,
                        &format_right_window(AppMode::Town, &None, &CommandMenuState::default(), battle),
                    );
                });
        });
}

pub fn spawn_sub_window<M: Component + Default>(
    parent: &mut ChildBuilder,
    font: Handle<Font>,
    inner_cols: usize,
    inner_rows: usize,
    initial_text: &str,
) {
    let outer_cols = inner_cols + 2;
    let outer_rows = inner_rows + 2;

    parent
        .spawn(Node {
            display: Display::Grid,
            grid_template_columns: vec![RepeatedGridTrack::px(outer_cols as u16, CELL_PX)],
            grid_template_rows: vec![RepeatedGridTrack::px(outer_rows as u16, CELL_PX)],
            ..default()
        })
        .with_children(|grid| {
            spawn_box_border(grid, font.clone(), outer_cols, outer_rows);

            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                Text::new(initial_text),
                TextFont {
                    font,
                    font_size: CELL_PX * 0.82,
                    ..default()
                },
                TextColor(palette::TEXT),
                M::default(),
            ));
        });
}

pub fn spawn_sub_message_window(
    parent: &mut ChildBuilder,
    font: Handle<Font>,
    inner_cols: usize,
    inner_rows: usize,
    message: &str,
) {
    let outer_cols = inner_cols + 2;
    let outer_rows = inner_rows + 2;

    parent
        .spawn(Node {
            display: Display::Grid,
            grid_template_columns: vec![RepeatedGridTrack::px(outer_cols as u16, CELL_PX)],
            grid_template_rows: vec![RepeatedGridTrack::px(outer_rows as u16, CELL_PX)],
            ..default()
        })
        .with_children(|grid| {
            spawn_box_border(grid, font.clone(), outer_cols, outer_rows);

            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: CELL_PX * 0.82,
                    ..default()
                },
                TextColor(palette::TEXT),
                MessageTextNode,
                TypewriterMessage {
                    full_text: message.to_string(),
                    shown_chars: 0,
                    timer: Timer::from_seconds(0.02, TimerMode::Repeating),
                },
            ));

            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                Text::new(""),
                TextFont {
                    font: font.clone(),
                    font_size: CELL_PX * 0.82,
                    ..default()
                },
                TextColor(palette::FRAME),
                MessageUnderlineNode,
                OverlayState::default(),
            ));

            grid.spawn((
                Node {
                    grid_column: GridPlacement::start_span(2, outer_cols as u16 - 2),
                    grid_row: GridPlacement::start_span(2, outer_rows as u16 - 2),
                    padding: UiRect::all(Val::Px(4.0)),
                    ..default()
                },
                Text::new(""),
                TextFont {
                    font,
                    font_size: CELL_PX * 0.82,
                    ..default()
                },
                TextColor(palette::TEXT_HIGHLIGHT),
                MessageHighlightNode,
                OverlayState::default(),
            ));
        });
}

pub fn spawn_box_border(
    grid: &mut ChildBuilder,
    font: Handle<Font>,
    outer_cols: usize,
    outer_rows: usize,
) {
    for row in 0..outer_rows {
        for col in 0..outer_cols {
            if let Some(part) = BoxPart::at(col, row, outer_cols, outer_rows) {
                grid.spawn((
                    Node {
                        grid_column: GridPlacement::start((col + 1) as i16),
                        grid_row: GridPlacement::start((row + 1) as i16),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    // 生成時は単線。選択中の種類は `apply_box_style_system` が反映する。
                    Text::new(BoxStyle::Single.glyph(part).to_string()),
                    TextFont {
                        font: font.clone(),
                        font_size: CELL_PX,
                        ..default()
                    },
                    TextColor(palette::FRAME),
                    BoxBorderCell(part),
                ));
            }
        }
    }
}

/// 選択中の罫線の種類を枠セルに反映する。
/// 種類が切り替わったときと、枠が新しく生成されたときだけ書き換える。
pub fn apply_box_style_system(
    style: Res<BoxStyleRes>,
    asset_server: Res<AssetServer>,
    added: Query<(), Added<BoxBorderCell>>,
    mut cells: Query<(&BoxBorderCell, &mut Text, &mut TextFont)>,
) {
    if !style.is_changed() && added.is_empty() {
        return;
    }
    let font: Handle<Font> = asset_server.load(style.0.font_path());
    for (cell, mut text, mut text_font) in &mut cells {
        *text = Text::new(style.0.glyph(cell.0).to_string());
        text_font.font = font.clone();
    }
}

pub fn update_bottom_window_layout_system(
    mode: Res<AppMode>,
    dialogue: Res<ActiveDialogue>,
    mut tri_query: Query<&mut Node, (With<TriSplitRowNode>, Without<DualSplitRowNode>)>,
    mut dual_query: Query<&mut Node, (With<DualSplitRowNode>, Without<TriSplitRowNode>)>,
) {
    if !mode.is_changed() && !dialogue.is_changed() {
        return;
    }
    let use_dual = is_dual_split_mode(*mode, &dialogue.0);
    for mut node in &mut tri_query {
        node.display = if use_dual {
            Display::None
        } else {
            Display::Flex
        };
    }
    for mut node in &mut dual_query {
        node.display = if use_dual {
            Display::Flex
        } else {
            Display::None
        };
    }
}

pub fn update_ui_scale_system(
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut ui_scale: ResMut<UiScale>,
) {
    if let Ok(window) = windows.get_single() {
        let base_width = 960.0_f32;
        let base_height = 640.0_f32;
        let scale_w = window.width() / base_width;
        let scale_h = window.height() / base_height;
        let scale = scale_w.min(scale_h).max(0.5);
        if (ui_scale.0 - scale).abs() > 0.002 {
            ui_scale.0 = scale;
        }
    }
}
