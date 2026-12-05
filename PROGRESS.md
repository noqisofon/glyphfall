# PROGRESS

夜間自動進行の記録。マイルストーンは上から順に1つずつ進める。

## マイルストーン状況
- [x] M1: ADR-0026 旅計画ロジック（core）— `TravelPlan` / `TravelTransport` / `TravelSimulation` は既存コミット b344f9d で実装済み。2026-12-02 に不足分（移動手段別の遭遇率倍率 徒歩1.0/馬0.8/馬車1.2）を追加し、テストも追加。`cargo test -p glyphfall-core` 82件成功。
- [x] M2: 暗転演出・旅計画UI（app）— b344f9d で実装済み（app/src/town/input.rs, ui/view.rs）。2026-12-04 に `cargo check -p glyphfall --all-targets` の成功を確認。
- [ ] M3: ADR-0004 の創発イベントを旅シミュに接続 — **一部完了**。抽選と戦闘接続、戦闘後の旅への復帰は済み。非戦闘イベントの中身は要判断（詰まり参照）。
- [ ] M4: 世界観プリセット（ADR-0025/0027）— **一部完了**（2026-12-05）。ADR-0025 の6軸・5種の世界・差分保存・階層の上書きを `core/src/world.rs` に実装。ADR-0027 の時代／様式と JSON 保存は要判断（詰まり参照）。
- [x] M5: `box_chars` enum 化（2026-12-06）。`[F2]` で単線→二重線→太線を切り替え。`cargo check` まで確認、**画面表示は未確認**。
- [ ] M6: CRT風スキャンライン

## 次にやること
- 「M3の要判断」「M4の要判断」に回答があれば、番号の若い方から残りを実装する。
- 回答が無ければ M6（CRT風スキャンライン）に着手する。
- 手元で `cargo run -p glyphfall` し、`[F2]` で3種の枠が切れ目なく表示されるか確認する。
- 手元で `cargo test -p glyphfall` を実行し、戦闘→旅復帰のテスト2件を確認する（夜間はBevyのビルドを避けるため未実行）。

## 2026-12-06 の作業
- M3・M4 の要判断が未回答のため、M5 に着手して実装した。
- app: `ui/box_chars.rs` を追加し、`BoxStyle`（単線／二重線／太線）と `BoxPart` を定義。`BoxStyleRes` と `apply_box_style_system` でゲーム画面の枠に反映する。
- Bizin Gothic には二重線の字形（U+2550〜U+256C）が無いため、**二重線の枠だけ同梱の Mint Mono で描画**する（アセットの追加なし）。
- 仮置き（違えば指示してほしい）: 切り替えキーは `[F2]`、既定は単線、切り替え時のメッセージは出さない、設定は保存しない、画面の操作ガイドには未記載（README のみ）。
- 対象はウィンドウ枠のみ。本文中の区切り線（旅画面・キャラクリの `─`）は単線のまま。
- 検証: `cargo check -p glyphfall --all-targets` 成功（警告なし）。`cargo test -p glyphfall-core` 90件成功。`rustc --test app/src/ui/box_chars.rs` で単体テスト2件成功。

## 2026-12-05 の作業
- M3 は要判断が未回答のため、M4 に着手した。
- core: `world` モジュールを追加。`WorldPreset`（基準3種）、`WorldSettings`（プリセット＋差分）、`WorldOverrides`、`resolve_for`（国→地域→町の順に上書き）。
- 「V1.04幼馴染誘拐祭り版」「仲間運Very Hard版」は ADR-0025 の指定どおり、ベース＋上書きで表現。
- ゲーム本体（旅・突発イベント・UI）にはまだ接続していない。既存の挙動は変わらない。
- 検証: `cargo test -p glyphfall-core` 90件成功（うち新規5件）。app は触っていない。

## 2026-12-04 の作業
- 修正: 旅の途中の戦闘で、目的地へ即移動して旅が打ち切られていた。ADR-0026 Decision 1 に合わせ、勝利・逃走後は暗転旅画面へ復帰するようにした（最終日の戦闘なら到着画面へ）。
- core: `SuddenEventCategory::is_hostile`、`TravelSimulation::begin_event_battle` / `finish_event_battle`、`TravelStepOutcome::message` を追加。
- app: `battle/input.rs` の戦闘終了処理を `leave_battle` にまとめ、旅の途中なら旅へ戻す。
- 敗北時は従来どおり宿屋へ戻り、旅は打ち切る（運賃は返金しない）。ADRに記述が無いので、違う扱いがよければ指示してほしい。
- 検証: `cargo test -p glyphfall-core` 85件成功。`cargo check -p glyphfall --all-targets` 成功（app のテストはコンパイル確認のみで未実行）。

## 2026-12-02 の作業
- ブランチ `nightly/20261202`。M1 の残差分を実装（`encounter_multiplier` / `TravelPlan::encounter_probability`、`advance_day` で使用）。
- M3 の現状メモ: `TravelSimulation::advance_day` は既に `try_trigger_sudden_event` を呼び、app/src/town/input.rs の EncounterEvent で Bandit/WildAnimal のみ戦闘接続している。残りカテゴリ（仲間候補・行き倒れ・検問・天候）の扱いが M3 の中身。

## 詰まり
- **M3の要判断**（ADR-0004/0013/0026 に中身が書かれていないため未実装。現状は Space で素通り）:
  1. 山賊の「交渉」、戦闘を「避ける」選択肢: 成功率、失敗時の扱い、費用。クマにも出すか。
  2. 仲間候補: 誰が、どんな条件で加入するか。控え（`ReserveRoster`）に入れるか、即同行か。
  3. 行き倒れ: 「助ける」の代償（やくそう消費？日数？）と見返り。クエスト引き継ぎは今やるか。
  4. 検問: 何を調べ、通れないと何が起きるか（所持金・免許・評判など）。
  5. 天候急変: 効果（所要日数+1、遭遇率変化、演出のみ、など）。
- **M4の要判断**（ADR-0025/0027 と `docs/daggerfall_dq_world_generation_spec.md`。どちらの ADR も Proposed のまま）:
  1. 2系統の関係: ADR-0025 は数値6軸＋世界観プリセット（識字率85%、乙女発生率0.3回/章）、仕様書は `eraPreset`／`stylePreset` と段階値（`literacyRate: "low"`、`damselEventFrequency: "medium"`）。0025 のプリセットは時代／様式の上に置き換わるのか、併存するのか。
  2. 乙女発生率: ADR-0025 は世界観プリセットの1軸、ADR-0027 はプリセット非連動の独立項目。どちらにするか。
  3. 時代／様式の既定値: 表が「寄り」「一部」「低〜中」などで値が定まらない。具体値と、時代と様式が同じ項目を持つ場合の優先順位。
  4. JSON 保存: 6軸のキー名。`serde` / `serde_json` を追加してよいか。
  5. ゲームへの接続: 治安（襲撃率/日）は旅の姿勢別遭遇率（15/35/65%）とどう合成するか。馬車の耐久度が0になったら何が起きるか。
- 馬車の耐久度減衰（ADR-0026 Decision 3）は、値（`carriage_wear_per_day`）は用意できたが、上の5が決まるまで未接続。
- `cargo check -p glyphfall` は `libasound2-dev libudev-dev` を apt で入れれば夜間環境でも通る（依存取得済みの状態からは約50秒）。
- **姿勢「慎重に」の所要日数**: ADR-0026 は「低リスク・長旅」だが、現実装・既存テストは慎重＝基準日数（普通と同じ）。長旅にする加算日数がADRに無いため未変更。要判断（例: +1日）。
- ADR-0026 は Status: Proposed のまま（変更していない）。

## 運用メモ
- 作業ブランチは固定名 `nightly-milestone-progress` の1本に積む（日付ブランチは廃止）。開始時に必ず `git fetch` して既存ブランチと PROGRESS.md を確認する。
