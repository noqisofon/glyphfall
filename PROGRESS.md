# PROGRESS

夜間自動進行の記録。マイルストーンは上から順に1つずつ進める。

## マイルストーン状況
- [x] M1: ADR-0026 旅計画ロジック（core）— `TravelPlan` / `TravelTransport` / `TravelSimulation` は既存コミット b344f9d で実装済み。2026-12-02 に不足分（移動手段別の遭遇率倍率 徒歩1.0/馬0.8/馬車1.2）を追加し、テストも追加。`cargo test -p glyphfall-core` 82件成功。
- [x] M2: 暗転演出・旅計画UI（app）— b344f9d で実装済み（app/src/town/input.rs, ui/view.rs）。今夜は `cargo check -p glyphfall` が2分で打ち切りになったため再検証できていない（未確認）。
- [ ] M3: ADR-0004 の創発イベントを旅シミュに接続（次回ここから）
- [ ] M4: 世界観プリセット（ADR-0025/0027）
- [ ] M5: `box_chars` enum 化
- [ ] M6: CRT風スキャンライン

## 2026-12-02 の作業
- ブランチ `nightly/20261202`。M1 の残差分を実装（`encounter_multiplier` / `TravelPlan::encounter_probability`、`advance_day` で使用）。
- M3 の現状メモ: `TravelSimulation::advance_day` は既に `try_trigger_sudden_event` を呼び、app/src/town/input.rs の EncounterEvent で Bandit/WildAnimal のみ戦闘接続している。残りカテゴリ（仲間候補・行き倒れ・検問・天候）の扱いが M3 の中身。

## 詰まり
- 馬車の耐久度減衰（ADR-0026 Decision 3）は ADR-0025 の世界観プリセットに依存し、ADR-0025/0027 は Proposed。M4 完了まで保留。
- `cargo check -p glyphfall`（Bevy）がこの環境では2分で完了せず。次回はバックグラウンド実行・キャッシュ利用を検討。
- **姿勢「慎重に」の所要日数**: ADR-0026 は「低リスク・長旅」だが、現実装・既存テストは慎重＝基準日数（普通と同じ）。長旅にする加算日数がADRに無いため未変更。要判断（例: +1日）。
- ADR-0026 は Status: Proposed のまま（変更していない）。

## 運用メモ
- 作業ブランチは固定名 `nightly-milestone-progress` の1本に積む（日付ブランチは廃止）。開始時に必ず `git fetch` して既存ブランチと PROGRESS.md を確認する。
