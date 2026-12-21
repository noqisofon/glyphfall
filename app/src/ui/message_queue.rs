//! メッセージの順次表示キュー（ADR-0029）。
//!
//! 返答のあとに通知を続けたいときなど、複数のメッセージを1件ずつキー入力で送って見せる。
//! 続きがあるあいだは入力ロックとなり、決定キー（Enter / Space）以外の操作は受け付けない。

use std::collections::VecDeque;

use bevy::prelude::*;

use super::{MessageTextNode, TypewriterMessage};

/// 続きがあることを示す記号（仮置き）。
pub const CONTINUE_MARK: &str = "　▼";

/// 複数のメッセージを順に表示する。`restore` はキューを読み終えたあとに
/// 文字送りなしで再表示する本文（下線を使える状態に戻すため）。
#[derive(Event, Debug, Clone)]
pub struct ShowMessageQueue {
    pub messages: Vec<String>,
    pub restore: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedMessage {
    pub text: String,
    /// 文字送りなしで即時に全文を出す。
    pub instant: bool,
}

#[derive(Resource, Default, Debug)]
pub struct MessageQueue {
    pending: VecDeque<QueuedMessage>,
    /// フレーム開始時点で入力ロック中だったか。決定キーで最後の1件に進んだフレームでも、
    /// そのキーを他の操作として拾わないよう、フレーム内ではこの値で判定する。
    frame_locked: bool,
}

impl MessageQueue {
    pub fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn is_frame_locked(&self) -> bool {
        self.frame_locked
    }

    pub fn clear(&mut self) {
        self.pending.clear();
    }

    /// キューを積み、すぐ表示するべき先頭を返す。残りは待たせる。
    pub fn begin(&mut self, messages: Vec<String>, restore: Option<String>) -> Option<QueuedMessage> {
        self.pending = messages
            .into_iter()
            .map(|text| QueuedMessage { text, instant: false })
            .chain(restore.map(|text| QueuedMessage { text, instant: true }))
            .collect();
        self.pending.pop_front()
    }

    pub fn next(&mut self) -> Option<QueuedMessage> {
        self.pending.pop_front()
    }
}

/// 入力ハンドラに付ける run condition。キュー待ちのあいだは偽。
pub fn message_unlocked(queue: Res<MessageQueue>) -> bool {
    !queue.is_frame_locked()
}

/// 決定キーでキューを1つ進める。フレームの最初（他の入力ハンドラより前）に走らせる。
pub fn advance_message_queue(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut queue: ResMut<MessageQueue>,
    mut message_query: Query<(&mut TypewriterMessage, &mut Text), With<MessageTextNode>>,
) {
    queue.frame_locked = queue.has_pending();
    if !queue.frame_locked
        || !(keyboard.just_pressed(KeyCode::Enter) || keyboard.just_pressed(KeyCode::Space))
    {
        return;
    }
    for (mut type_msg, mut text) in &mut message_query {
        let total = type_msg.full_text.chars().count();
        if type_msg.shown_chars < total {
            // 文字送りの途中なら全文を出す
            type_msg.shown_chars = total;
            *text = Text::new(type_msg.full_text.clone());
            continue;
        }
        let Some(next) = queue.next() else { continue };
        show_queued(&next, &mut type_msg, &mut text);
    }
}

pub fn show_queued(message: &QueuedMessage, type_msg: &mut TypewriterMessage, text: &mut Text) {
    type_msg.full_text = message.text.clone();
    type_msg.timer.reset();
    if message.instant {
        type_msg.shown_chars = message.text.chars().count();
        *text = Text::new(message.text.clone());
    } else {
        type_msg.shown_chars = 0;
        *text = Text::new("");
    }
}

/// 続きがあるメッセージが全文表示されたら、末尾に続き記号を付ける。
/// `full_text` は変えないので、下線の判定には影響しない。
pub fn continue_mark_system(
    queue: Res<MessageQueue>,
    mut message_query: Query<(&TypewriterMessage, &mut Text), With<MessageTextNode>>,
) {
    if !queue.has_pending() {
        return;
    }
    for (type_msg, mut text) in &mut message_query {
        if type_msg.shown_chars < type_msg.full_text.chars().count() {
            continue;
        }
        let desired = format!("{}{}", type_msg.full_text, CONTINUE_MARK);
        if text.0 != desired {
            *text = Text::new(desired);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(q: &MessageQueue) -> Vec<(String, bool)> {
        q.pending.iter().map(|m| (m.text.clone(), m.instant)).collect()
    }

    #[test]
    fn begin_returns_first_and_keeps_rest_with_restore_last() {
        let mut q = MessageQueue::default();
        let first = q
            .begin(vec!["返答".into(), "通知".into()], Some("返答".into()))
            .unwrap();
        assert_eq!(first.text, "返答");
        assert!(!first.instant);
        assert_eq!(
            texts(&q),
            vec![("通知".to_string(), false), ("返答".to_string(), true)]
        );
        assert!(q.has_pending());
    }

    #[test]
    fn queue_unlocks_after_last_is_taken() {
        let mut q = MessageQueue::default();
        q.begin(vec!["a".into(), "b".into()], None);
        assert!(q.has_pending());
        assert_eq!(q.next().unwrap().text, "b");
        assert!(!q.has_pending());
        assert!(q.next().is_none());
    }

    #[test]
    fn single_message_leaves_no_pending() {
        let mut q = MessageQueue::default();
        assert!(q.begin(vec!["a".into()], None).is_some());
        assert!(!q.has_pending());
    }

    #[test]
    fn clear_drops_pending() {
        let mut q = MessageQueue::default();
        q.begin(vec!["a".into(), "b".into()], Some("a".into()));
        q.clear();
        assert!(!q.has_pending());
    }

    fn queue_app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>();
        app.init_resource::<MessageQueue>();
        app.add_systems(Update, advance_message_queue);
        app.world_mut().spawn((
            Text::new(""),
            MessageTextNode,
            TypewriterMessage {
                full_text: "返答".into(),
                shown_chars: 2,
                timer: Timer::from_seconds(0.02, TimerMode::Repeating),
            },
        ));
        app
    }

    fn press_enter(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
    }

    fn current(app: &mut App) -> (String, usize) {
        let mut q = app.world_mut().query::<&TypewriterMessage>();
        let t = q.single(app.world());
        (t.full_text.clone(), t.shown_chars)
    }

    #[test]
    fn enter_advances_one_at_a_time_and_locks_until_last() {
        let mut app = queue_app();
        app.world_mut()
            .resource_mut::<MessageQueue>()
            .begin(vec!["返答".into(), "通知".into()], Some("返答".into()));

        // 返答が全文表示済み: 1回目の決定キーで通知へ（文字送りは0から）
        press_enter(&mut app);
        assert_eq!(current(&mut app), ("通知".to_string(), 0));
        assert!(app.world().resource::<MessageQueue>().is_frame_locked());

        // 文字送りの途中の決定キーは全文表示にとどまる
        press_enter(&mut app);
        assert_eq!(current(&mut app), ("通知".to_string(), 2));
        assert!(app.world().resource::<MessageQueue>().has_pending());

        // 次の決定キーで返答を即時再表示。このフレームはまだロック扱い
        press_enter(&mut app);
        assert_eq!(current(&mut app), ("返答".to_string(), 2));
        assert!(app.world().resource::<MessageQueue>().is_frame_locked());
        assert!(!app.world().resource::<MessageQueue>().has_pending());

        // 次のフレームからロック解除
        app.update();
        assert!(!app.world().resource::<MessageQueue>().is_frame_locked());
    }
}
