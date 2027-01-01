# PROGRESS

夜間自動進行の記録。マイルストーンは上から順に1つずつ進める。

## マイルストーン状況
- [x] M1: ADR-0026 旅計画ロジック（core）— `TravelPlan` / `TravelTransport` / `TravelSimulation` は既存コミット b344f9d で実装済み。2026-12-02 に不足分（移動手段別の遭遇率倍率 徒歩1.0/馬0.8/馬車1.2）を追加し、テストも追加。`cargo test -p glyphfall-core` 82件成功。
- [x] M2: 暗転演出・旅計画UI（app）— b344f9d で実装済み（app/src/town/input.rs, ui/view.rs）。2026-12-04 に `cargo check -p glyphfall --all-targets` の成功を確認。
- [x] M3: ADR-0004 の創発イベントを旅シミュに接続（2026-12-06）。山賊の交渉・回避と仲間候補の加入は「スキル補正＋関連フレーズ加算」の成功値で判定。行き倒れ・検問・天候は叩き台どおり。方針は ADR-0004 末尾に追記済み。値はすべて仮値（下の一覧）。
- [ ] M4: 世界観プリセット（ADR-0025/0027）— **12/24・12/26 の決定1〜8はすべて実装済み（12-28）。値は仮値、実機確認待ち**。（以下は12-25時点の記述）ADR-0025 の6軸・5種の世界・差分保存・階層の上書き（2026-12-05）、時代／様式と3層の重ね方（2026-12-12）、JSON 保存（`core/src/world/json.rs`、12-25）まで実装。残りは乙女発生率の独立項目化、名前付きプリセットの部分上書き、app（ゲーム本体）への接続（下の「2026-12-25 の作業」参照）。
- [x] M5: `box_chars` enum 化（2026-12-06）。`[F2]` で単線→二重線→太線を切り替え。`cargo check` まで確認、**画面表示は未確認**。
- [x] M6: CRT風スキャンライン（2026-12-07）。`app/src/ui/scanline.rs`＋`scanline.wgsl`。Core2d のトーンマップ後にカスタムポストプロセスパスを挿入し、暗線と周辺減光を重ねる。`[F3]` で入切。`cargo check -p glyphfall --all-targets` 成功。**実際の画面表示・シェーダーの実行は未確認**。

## M4 の決定（2026-12-24 りひにー）
下の「詰まり」の「M4の未決」1〜6と「慎重に」の所要日数は、以下で決定（古い記述より優先）。次の作業で実装する。
1. 乙女発生率: 世界観プリセットと非連動の独立項目にする（6軸から外す。ADR-0027 の扱い）。
2. 時代と様式が同じ項目を持つ場合: 「様式が勝つ」。
3. 名前付きプリセット: 一部の軸だけ上書きし、時代・様式の差を残す。
4. JSON 保存: `serde` / `serde_json` を追加してよい。段階値で保存し、キー名は仕様書（`literacyRate` 等）に合わせる。
5. 治安: 姿勢別の遭遇率に「襲撃率 ÷ 基準の10%」を掛け、上限を設ける（上限の値は実装時に仮置きして記録する）。
6. 馬車の耐久度が0: 残りの道のりは徒歩になる。
7. `GRADE_TABLE` / `BASELINE_AXES` の値: 遊んで違和感が出るまで仮値のまま。
8. 姿勢「慎重に」: 所要日数 +1日。

## M4 の決定（2026-12-26 りひにー）
下の「詰まり」の「M4 決定1・3の具体化」と「馬車耐久度・治安の app への接続」は、以下で決定（古い記述より優先）。次の作業で実装する。
1. V1.04幼馴染誘拐祭り版: 「中央領の上書き＋乙女発生頻度 `very_high`」の名前付きプリセットとして残す。乙女発生頻度は `WorldSettings` の独立項目。
2. JSON のキー: `settings.damselEventFrequency`（旧 `damselEventsPerChapter` は置き換え）。段階は `low`/`medium`/`high`/`very_high` = 0.2/0.3/0.6/1.0回/章。既定は `medium`。
3. 名前付きプリセットの部分上書き（ここに無い軸は時代・様式の値。情報開示はどれも上書きしない）:
   - 豊かな中央領: 治安3%、耐久減衰2、仲間運60%
   - 辺境の無法地帯: 治安22%、耐久減衰8
   - 識字ある神権都市: 識字95%、治安5%、耐久減衰6、仲間運15%
   - V1.04版は中央領、仲間運Very Hard版は辺境（＋仲間運5%）を土台にし、土台の変更を引き継ぐ。
   - 乙女発生頻度を上書きするのは V1.04版だけ。
4. 世界設定は app の Resource `WorldSettingsRes` に持つ。設定画面はまだ作らない。
5. 馬車（所持していない乗合馬車）の耐久度: 旅ごとに 1〜100 の一様乱数で引き直し、`TravelSimulation` に持たせる。持ち越さない。
   - 耐久度が30以下なら、乗る前に状態がうっすら分かる一言を出す（例:「車軸がぎしぎし鳴っている」）。数値は見せない。
   - 壊れたら残りは徒歩の日数に換算し、遭遇率の倍率も徒歩の1.0に戻す。運賃は返金しない。
6. app の世界設定の初期値は、当面 `eraPreset = late_medieval`（襲撃率10%＝遭遇率が今と変わらない）。様式は `historical_fantasy`。

## 次にやること
- 「M4 の決定（2026-12-26）」の1〜6は実装済み（1〜3は12-27、4〜6は12-28）。M4 の残りは実機確認のみ（下の手動確認）。馬車を選んで旅し、耐久度が低いときの予兆の一言・途中で壊れて徒歩になる流れを `cargo run -p glyphfall` で見る。
- **届け物クエストを手元で遊んで確認する**（`cargo run -p glyphfall`）: (1) 王都の中央広場（噴水の右下）の商人に[Z]「はなす」→[2]「おぼえる」で「届け物」→[1]「たずねる」→「届け物」で小包を預かる (2) 西の街道口で[2]ベルクを選んで出発。旅の中日に必ず山賊が出る (3) ベルク右寄りの鍛冶屋に「届け物」を尋ねると受取証と150G (4) 西の街道口から王都へ戻れる。
- クエストの仮置き（下の一覧）を直したい場合は指示してほしい。
- 手元で `cargo run -p glyphfall` し、`[F3]` でスキャンラインが入切できるか、字が読みにくくないか確認する。濃さ・周期・周辺減光は `ui/scanline.rs` の `DEFAULT_*`（仮値: 0.22 / 3px / 0.35）。
- M4 の未決（下の詰まり）に回答があれば、JSON 保存・ゲームへの接続を実装する。回答がなくても `GRADE_TABLE` 等の仮値の調整は不要（りひにーが値を決めるまで据え置き）。
- 旅イベントの手動確認: 大胆に・徒歩で出発して突発イベントを出し、[1][2][3]の選択と成功率表示を見る。
- りひにーが手元で旅の山賊戦を確認する: (1) 勝利後に暗転旅画面へ戻り日数が1日進む (2) 逃走後も同様に戻る (3) 戦闘の魔物が出発地の街に引っ張られない。
- 手元で `cargo run -p glyphfall` し、`[F2]` で3種の枠が切れ目なく表示されるか確認する。

## 2027-01-02 の作業
- M1〜M6 は実装済み。M4 の残りは実機確認のみで、新しい決定・Issue・PR の更新なし（master は PR #27 マージのまま、Issue #22 は open のまま）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 149件成功。

## 2027-01-01 の作業
- M1〜M6 は実装済み。M4 の残りは実機確認のみで、新しい決定・Issue・PR の更新なし（master は PR #27 マージのまま、Issue #22・#5 は open のまま）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 149件成功。

## 2026-12-31 の作業
- M1〜M6 は実装済み。M4 の残りは実機確認のみで、新しい決定・Issue・PR の更新なし（master は PR #27 マージのまま）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 149件成功。

## 2026-12-30 の作業
- M1〜M6 は実装済み。M4 の残りは実機確認のみで、新しい決定・Issue・PR の更新なし（master は PR #27 マージのまま、Issue #22 は open のまま）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 149件成功。

## 2026-12-29 の作業
- M1〜M6 は実装済み。M4 の残りは実機確認のみで、新しい決定・Issue・PR の更新なし（master は PR #27 マージのまま）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 149件成功。

## 2026-12-28 の作業（M4: 12/26 の決定4〜6 を実装）
- 決定5: `TravelSimulation` に `raid_percent`／`carriage_wear_per_day`／`carriage_durability`／`carriage_ride_days` を追加。`roll_carriage_durability` で旅ごとに 1〜100 の一様乱数を引き、`carriage_omen()` は耐久度30以下のとき「乗合馬車の車軸がぎしぎしと鳴っている。」を返す（数値は出さない）。`start_travel` で `carriage_trip` により馬車で進める日数を決め、壊れたら残りを徒歩の日数（仮換算は 12-25 のまま）にして総日数に反映。壊れた日の台詞は `CARRIAGE_BREAKDOWN_MESSAGE`（仮の文言）。運賃は返金しない。
- 突発イベントの基礎確率は `encounter_probability_on_day`（姿勢×その日の移動手段×治安倍率）。馬車が壊れたあとは徒歩の倍率1.0。`advance_day` の峠山賊の中日は `total_days` から求める（馬車が壊れて日数が変わっても中日にずれない）。
- 決定4・6: app に `app/src/world.rs`（`WorldSettingsRes`、初期値 late_medieval＋historical_fantasy＝襲撃率10%・減衰5）。旅で移動姿勢を選んだ時点で世界の値を旅に渡し、耐久度を引き直して、予兆があれば移動手段選択のメッセージに添える。設定画面は作っていない。
- 既定の世界では襲撃率10%なので遭遇率は従来と変わらない。
- 検証: `cargo test -p glyphfall-core` 149件成功（新規5件）、`cargo clippy -p glyphfall-core --all-targets` 警告なし、`cargo check -p glyphfall --all-targets` 成功。app のテスト（新規1件＋既存）はビルドが9分超で打ち切り**未実行**。画面表示は未確認。
- 未対応: 移動手段選択の画面（ui/view.rs）の所要日数表示は耐久度を反映しない（耐久度は秘密なので、壊れる可能性は予兆の一言だけで示す方針）。

## 2026-12-27 の作業（M4: 12/26 の決定1〜3 を core に実装）
- 決定1・2: `EventsPerChapter`（数値軸）を廃止し、6軸から乙女発生率を外した。独立項目 `DamselFrequency`（low/medium/high/very_high = 0.2/0.3/0.6/1.0回/章、既定 medium）。`WorldSettings::damsel_override`（プレイヤー指定）→ 名前付きプリセット → medium の順で `damsel_frequency()` が決まる。JSON は `settings.damselEventFrequency`（旧 `damselEventsPerChapter` は読まない）。
- 決定3: 名前付きプリセットを部分上書きに変更。中央領=治安3%・減衰2・仲間運60%／辺境=治安22%・減衰8／神権都市=識字95%・治安5%・減衰6・仲間運15%。V1.04版は中央領を土台に乙女 `very_high`、仲間運Very Hard版は辺境を土台に仲間運5%。情報開示はどれも上書きしない。そのため時代・様式の識字率などの差が残る。
- 検証: `cargo test -p glyphfall-core` 144件成功（world の新規3件・既存テスト更新）、`cargo clippy -p glyphfall-core --all-targets` 警告なし。app は world を使っていないため未接続・未変更。
- 注意: `cargo fmt` が無関係な5ファイルまで整形したので戻した（world 関連2ファイルのみ整形）。

## 2026-12-26 の作業
- M4 の残り（乙女発生率の独立項目化・名前付きプリセットの部分上書き・app 接続）の要判断は未回答（master・Issue・PR に更新なし）。設計判断が要るため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 141件成功。

## 2026-12-25 の作業（M4: 12/24 の決定を実装）
- 決定8: 姿勢「慎重に」の所要日数を +1日にした（`CAUTIOUS_EXTRA_DAYS`）。慎重のテストは新しい値に更新し、慎重を使っていた旅テスト2件は普通に変更（挙動の意図は同じ）。画面の説明文も「+1日」に更新。
- 決定5: 治安。`security_multiplier(襲撃率%)` = 襲撃率 ÷ 10%、**上限 2.0（仮置き）**。`TravelPlan::encounter_probability_in_world(襲撃率)` で姿勢別×手段別の確率に掛け、0〜1 に丸める。既存の `encounter_probability()` は変えていない（app は未接続のため挙動は変わらない）。
- 決定6: 馬車の耐久度が0。`carriage_trip(耐久度, 1日の減衰, 馬車日数)` を追加。耐久度が尽きた日までは乗り、残りは徒歩（**仮の換算**: 残りの馬車日数 × 徒歩3日/馬車2日、切り上げ）。耐久度は100スタート想定（`CARRIAGE_MAX_DURABILITY`）。純関数のみで、旅シミュレーション本体・app へは未接続。
- 決定4: JSON 保存。`serde_json` のみ追加（`serde` 本体は不要だったので追加していない）。`WorldSettings::to_json`／`from_json`（`_str` 版あり）。`formatVersion` 必須、知らないキー・値は無視して既定にフォールバック、未来の版はエラー。保存は時代・様式・名前付きプリセット・詳細設定の差分だけ。
  - キー名: `eraPreset` / `stylePreset` / `settings.literacyRate` / `settings.security` / `settings.infrastructureDurability`（値は `very_low`〜`high`）。仕様書に無いため**仮に決めたキー**: `namedPreset`、`settings.infoDisclosure`（0〜3）、`settings.companionLuck`（%）、`settings.damselEventsPerChapter`（数値）。段階値の表にない数値（例: 治安22%）の詳細設定は保存できずエラー。
- 検証: `cargo test -p glyphfall-core` 141件成功（新規11件）、`cargo clippy -p glyphfall-core --all-targets` 警告なし、`cargo check -p glyphfall --all-targets` 成功（libasound2-dev/libudev-dev を apt で導入）。app のテストは未実行。
- 未実装（次回以降）: 決定1（乙女発生率を6軸から外す）と決定3（名前付きプリセットの部分上書き）は、下の詰まりのとおり判断が要るため止めた。

## 2026-12-24 の作業
- M4 の未決は引き続き未回答（Issue・PR・master に更新なし）。設計判断が要るため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 130件成功。

## 2026-12-23 の作業
- M4 の未決は未回答（ADR-0025/0026/0027 は Proposed のまま、Issue・PR・master にも更新なし）。設計判断が要るため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 130件成功。

## 2026-12-22 の作業（届け物クエスト）
- りひにー指定の小さなクエストを追加した。依頼人（王都の行商の商人）→ 峠を越える旅（山賊）→ 届け先（都市ベルクの鍛冶屋）→ 報酬。
- core: 区域 `AreaId::PassCity` と地図、NPCタイル2種、会話相手 `Client`／`Recipient`、`travel::destinations_from`、峠の山賊（`pass_ambush_done`）。
- app: 行き先選択を[1][2]の2択にした（王都のみ）。移動手段の画面の日数は行き先に応じて表示。NPCの絵は同梱の既存スプライトを流用（アセット追加なし）。
- クエストの進行は所持品（`商人の小包` → `受取証`）で判定し、新しい状態は持たない。
- 検証: `cargo test -p glyphfall-core` 130件成功、`cargo test -p glyphfall` 57件成功、`cargo clippy -p glyphfall-core --all-targets` 警告なし。**実機の見た目と通しプレイは未確認**。

### 届け物クエストの仮置き（ADR に無いので暫定。違えば直す）
| 項目 | 仮の内容 |
| :--- | :--- |
| 都市名 | ベルク（既存のトリポリはマンティコア関所・迂回路10日の設定があるため使わなかった） |
| 依頼人／届け先 | 王都の行商の商人／ベルクの鍛冶屋 |
| 所要日数 | 通常の旅 +2日（`PASS_EXTRA_DAYS`、徒歩5日・馬3日・馬車4日）。費用は据え置き |
| 山賊 | 行きは中日に必ず1回（戦う／交渉／避けるは従来どおり）。帰りは通常の抽選のみ |
| 報酬 | 150G、評判+1。受けられるのは1回だけ |
| 敗北したとき | 従来どおり宿屋へ戻る。小包は持ったままなので再挑戦できる |

## 2026-12-21 の作業
- りひにーの方針（2026-12-21）: 未決事項を決めるより、小さく遊べるものを作ることに注力する。M4 の未決は引き続き保留。
- Issue #22 を案Bで実装した（ADR-0029、Status は Proposed のまま）。`app/src/ui/message_queue.rs` を追加し、アイテム入手通知を返答に連結せずキューで1件ずつ表示（Enter/Space で送り、続き記号 `▼`）。続きがある間は他の入力を受け付けず、読み終えたら会話本文を即時再表示。下線は `full_text == current_text` のときだけ描く。
- 検証: `cargo test -p glyphfall` 56件成功（新規5件。コミット前に実行）、`cargo test -p glyphfall-core` 126件成功、`cargo check -p glyphfall --all-targets` 警告なし。**実機の見た目（▼の位置・5行に収まるか）は未確認**。
- 他の連結メッセージ（旅イベントなど）は未移行。はみ出しが出たら個別に移す。
- M4 の未決は未回答（ADR-0025/0026/0027 は Proposed のまま、Issue #22 も更新なし、master にも新規コミットなし）。設計判断が要るため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 126件成功。

## 2026-12-20 の作業
- M4 の未決は未回答（ADR-0025/0026/0027 は Proposed のまま、Issue #22・#5 も更新なし、master にも新規コミットなし）。設計判断が要るため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 126件成功。

## 2026-12-19 の作業
- M4 の未決は未回答（ADR-0025/0026/0027 は Proposed のまま、Issue #22・#5 も更新なし）。設計判断が要るため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 126件成功。

## 2026-12-16〜12-18 の作業
- M4 の未決は未回答（12/18 時点で ADR-0025/0027 は Proposed のまま、Issue・PR にも更新なし）。設計判断が要るため新規実装なし（Issue #22 も対応案の選択待ち）。
- 検証: 各日 `cargo test -p glyphfall-core` 126件成功。12/18 は `cargo clippy -p glyphfall-core --all-targets` も実行し成功。

## 2026-12-15 の作業
- M4 の未決は未回答（ADR-0025/0027 は Proposed のまま、Issue・PR にも回答なし）。
- M6 で残っていた app の警告4件を解消した（`ScanlineSettings` の `ShaderType` 派生による未使用警告。構造体を内側のモジュールに移して抑止。挙動は変えていない）。
- 検証: `cargo test -p glyphfall-core` 126件成功、`cargo clippy -p glyphfall-core --all-targets` 警告なし、`cargo check -p glyphfall --all-targets` 成功（警告なし）。app のテストはビルドが時間内に終わらず打ち切り（未実行）。

## 2026-12-13 の作業
- PR #27 が master にマージされていた（作業ブランチは削除されていたので、最新の master から作り直した）。
- M4 の未決は未回答（ADR-0025/0027 は Proposed のまま、PR・Issue にも回答なし）。設計判断なしで進められるマイルストーン作業が無いため新規実装なし。
- Issue #22（通知の連結でメッセージがはみ出すおそれ）は、対応案 A（窓を1行広げる）／B（順に表示する）の選択が要るため未着手。選んでもらえれば夜間作業で対応できる。
- 検証: `cargo test -p glyphfall-core` 126件成功。

## 2026-12-12 の作業（その3: PR #27 のレビュー対応）
- 仲間勧誘で、関連フレーズ3件以上の自動加入時に乱数を消費しないようにした（テスト1件追加）。
- 旅の戦闘に入るとき `last_encounter_pos` を外し、勝利時の `clear_defeated_monster()` が出発地の地図を書き換えないようにした（念のため。コード上は旅の開始時点で既に空のはず）。
- `begin_event_battle()` は近道でテスト専用、本体の戦闘突入は `apply_event_resolution`（`StartBattle`）が正、とコメントで明記。
- `test_helping_dying_traveler_pays_back` の意味のないアサーションを「やくそうが0個」の直接確認に修正。
- 山賊との交渉は所持金0Gでも成功する。**仕様として確定（りひにー、2026-12-12）**。0Gのときだけ文言を「奪うものがないと見て、山賊は舌打ちして道を空けた。」に変えた（テスト1件追加）。
- 検証: `cargo test -p glyphfall-core` 126件成功、`cargo test -p glyphfall` 51件成功（app のテストを初めて全件実行。これまで未実行だった旅イベント・戦闘復帰のテストも含む）。**実機での山賊戦の確認は未実施**。

## 2026-12-12 の作業（その2: M4 時代・様式）
- りひにーの決定（2026-12-12、下の「解決済みの詰まり」）を受けて実装。
- core `world.rs`: `EraPreset`（4時代）・`StylePreset`（narrowpa／historical_fantasy）・`Grade`（段階値）・`GRADE_TABLE`・`BASELINE_AXES`・`era_defaults`／`style_defaults` を追加。`WorldSettings` は「時代・様式・名前付きプリセット（任意）・詳細設定の差分」を持つ形に変更。
- 重ねる順（後ろほど優先）: 基準値 → 時代 → 様式 → 名前付きプリセット（ADR-0025 の5種） → プレイヤーの詳細設定 → 国 → 地域 → 町。
- 6軸の定義は `define_world_axes!` マクロの1か所にまとめた。軸を足すときはマクロに1行と `BASELINE_AXES` に1値を足せば `WorldAxes`／`WorldOverrides`／差分計算がそろう。
- 時代・様式の JSON の値（`early_medieval` など）は `key()`／`from_key()` で持つが、JSON の読み書き自体は未実装。
- ゲーム本体には未接続（既存の挙動は変わらない）。
- 検証: `cargo test -p glyphfall-core` 124件成功（world の新規4件）、`cargo clippy -p glyphfall-core` 警告なし。

### M4 仮値一覧（すべて `core/src/world.rs` の「仮値テーブル」節）
段階値 → 数値（`GRADE_TABLE`）。治安と耐久度は「段階が高い＝良い世界」の向き。

| 段階 | 識字率 | 襲撃率/日（治安） | 馬車減衰/日（耐久度の減りにくさ） |
| :--- | :--- | :--- | :--- |
| 極低 | 5% | 25% | 10 |
| 低 | 20% | 20% | 8 |
| 低〜中 | 35% | 14% | 6 |
| 中 | 50% | 10% | 5 |
| 中〜高 | 70% | 6% | 3 |
| 高 | 85% | 3% | 2 |

時代・様式の段階（仕様書の表の読み替え。「耐久度の減りやすさ=極めて高」は減りにくさ=極低として扱う）:

| | 識字率 | 治安 | 耐久度の減りにくさ | 情報開示（hiddenParameters からの仮対応） |
| :--- | :--- | :--- | :--- | :--- |
| early_medieval | 極低 | 低 | 極低 | 1 最小限（hidden 寄り） |
| high_medieval | 低 | 低〜中 | 低 | 1 最小限 |
| late_medieval | 中 | 中 | 中 | 1 最小限 |
| renaissance | 中〜高 | 中〜高 | 中 | 2 標準（一部 appraisable） |
| narrowpa | 高 | 高 | 高 | 3 親切（visible 寄り） |
| historical_fantasy | （時代のまま） | （時代のまま） | （時代のまま） | （時代のまま） |

- どこも指定しない軸の基準値（`BASELINE_AXES`）: 識字率50%・襲撃率10%・減衰5・情報開示2・乙女0.3回/章・仲間運35%。
- 乙女発生率と仲間運は時代・様式では変えない（乙女発生率の扱いが未決のため）。
- 時代・様式を指定しないときの既定: `high_medieval` ＋ `historical_fantasy`（仕様書 7節の例）。
- 名前付きプリセットの基準3種（中央領・辺境・神権都市）は ADR-0025 の表の6軸**すべて**を上書きする。つまり選ぶと時代・様式による6軸の差は消え、時代・様式は今後足す6軸以外の項目（ギルド構成など）にだけ効く。部分上書きにするかは未決。

## 2026-12-12 の作業
- M4 の要判断は未回答（ADR-0025/0027 は Proposed のまま、master・Issue・コミットコメントにも更新なし）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 120件成功。

## 2026-12-11 の作業
- M4 の要判断は未回答（ADR-0025/0027 は Proposed のまま、master・Issue にも更新なし）。設計判断なしで進められる作業が無いため新規実装なし。
- 検証: `cargo test -p glyphfall-core` 120件成功、`cargo clippy -p glyphfall-core` 警告なし。

## 2026-12-10 の作業
- M4 の要判断が未回答のまま。設計判断なしで進められる作業が無いため新規実装なし。`cargo test -p glyphfall-core` 120件成功を確認。実機確認と M4 の要判断への回答待ち。

## 2026-12-09 の作業
- M4 の要判断が未回答のため、設計判断の要らない M3 の表示不具合を修正した。判定なしで成功する場合（「裏の抜け道」を持つときの山賊を「避ける」、関連フレーズ3件以上の勧誘）に、画面には成功率が出ていた。
- core に `choice_forecast` / `ChoiceForecast` を追加し、解決処理と表示が同じ判断を使うようにした。解決の結果と乱数の使い方は変えていない。
- 表示の文言は仮置き: `(威圧判定なし 確実に成功)` / `(話術判定なし 確実に成功)`。
- 検証: `cargo test -p glyphfall-core` 120件成功（新規1件）。`cargo check -p glyphfall --all-targets` 成功（M6 由来の既存の警告4件のみ）。画面表示は未確認。

## 2026-12-08 の作業
- M1〜M6 は実装済み／M4 の残りは要判断が未回答のため、新規実装なし。`cargo test -p glyphfall-core` 119件成功を再確認。実機確認（[F2]/[F3]・旅イベント）と M4 の要判断への回答待ち。

## 2026-12-07 の作業（その2: 創発イベントのちしき分岐）
- 指示: 創発イベント5件（山賊・仲間候補・行き倒れ・検問・天候）の結果を「ちしき（フレーズ所持）」で分岐させる。値は仮値で定数化。クマは対象外。
- 既存の「フレーズ1件+10%」の確率加算はそのまま残し、その上に結果そのものが変わる分岐を `core/src/town/travel_event.rs` 先頭の定数で追加。テスト6件追加、`cargo test -p glyphfall-core` 119件成功、`cargo check -p glyphfall --all-targets` 成功。

### ちしき分岐の仮値一覧（すべて `travel_event.rs` の定数）
| イベント | 条件のフレーズ | 結果 | 定数 |
| :--- | :--- | :--- | :--- |
| 山賊（交渉・成功時） | 通行料 | 通行料が15G→5G | `BANDIT_TOLL_PHRASE` / `BANDIT_TOLL_GOLD_DISCOUNTED`=5 |
| 山賊（避ける） | 裏の抜け道 | 判定なしで成功 | `BANDIT_SHORTCUT_PHRASE` |
| 仲間候補（声をかける） | 候補の関連フレーズを3件以上 | 判定なしで加入 | `COMPANION_AUTO_JOIN_PHRASES`=3 |
| 行き倒れ（助ける） | 冒険者ギルド | やくそう無しでも助けられる。礼金15G・評判+1 | `DYING_FIRST_AID_PHRASE` / `DYING_FIRST_AID_REWARD_GOLD`=15 |
| 検問（免許なし） | 冒険者ギルド | 通行税が半額（10G／低評判は20G） | `CHECKPOINT_GUILD_PHRASE` |
| 検問（免許なし） | 裏の抜け道 | 税0Gで迂回、日数+1（半額より優先） | `CHECKPOINT_DETOUR_PHRASE` / `CHECKPOINT_DETOUR_DAYS`=1 |
| 天候急変 | 洞穴 | 洞穴で雨宿りし、遅れ0日 | `WEATHER_SHELTER_PHRASE` |
- 検問の優先順位: 免許 ＞ 迂回（裏の抜け道） ＞ 半額（冒険者ギルド） ＞ 通常。
- 注意: （選択肢の成功率表示の食い違いは 2026-12-09 に修正済み）「通行料」「裏の抜け道」は手帳に入れる手段がまだ無い（M3の詰まり参照）ため、現状ゲームでは発動しにくい。

## 2026-12-07 の作業（M6）
- M4 は要判断が未回答のため M6 に着手。README の方針（`bevy::core_pipeline` のカスタムポストプロセスパス）どおり実装。WGSL は `load_internal_asset!` で埋め込み、assets/ は触っていない。
- 仮置き: 既定は入（`[F3]` で切替）、設定は保存しない、画面の操作ガイドには未記載、周期は物理ピクセル基準（UIスケールで変わらない）。
- 検証: `cargo check -p glyphfall --all-targets` 成功（`ShaderType` 派生由来の警告4件あり）、`cargo test -p glyphfall-core` 113件成功。app のテスト（`scanline` の入切テスト1件）はビルドが9分超で打ち切り**未実行**。シェーダーのコンパイルは実行時なので**未検証**。
- 夜間環境で `cargo check` するには `apt-get update` のあと `libasound2-dev libudev-dev` が必要。

## 2026-12-06 の作業（その2: M3）
- core: `skill.rs`（`SkillKind`＝話術・威圧、`SkillSet`、成功値の計算と判定）、`town/travel_event.rs`（選択肢・効果の解決）、`TravelSimulation::apply_event_resolution`（日数加算・戦闘待ち・メッセージ連結）を追加。技能は固定値のみで成長なし。種類を足すときは `SkillKind` の列挙子と `ALL`・`label`・初期値を更新する。
- app: 突発イベント中は [1][2][3] で選択（選択肢が1つのイベントは Space/Enter）。選択肢に技能判定の成功率と関連フレーズ件数を表示。仲間は `PartyStateRes` か `ReserveRosterRes` へ加わる。`TravelSkillsRes` を追加。
- 仕様の選び方（ADR に書かれていない部分は仮置き）: 山賊は「戦う／交渉／避ける」、クマは戦闘のみ、仲間候補は「声をかける／見送る」、行き倒れは「助ける／見捨てる」。失敗した交渉・回避は戦闘へ。
- 検証: `cargo test -p glyphfall-core` 113件成功（新規23件）。`cargo check -p glyphfall --all-targets` 成功（警告なし）。app のテストは追加したが、ビルドが9分以上かかり打ち切ったため**未実行**。

### M3 仮値一覧
成功値(%) = 基礎 + 技能補正 + フレーズ加算 − 難度ペナルティ（5〜95にクランプ）。出目1〜100が成功値以下なら成功。

| 項目 | 値 | 定義 |
| :--- | :--- | :--- |
| 基礎成功値 | 30 | `skill::BASE_CHANCE` |
| 技能補正 | 技能値 × 50% | `skill::SKILL_WEIGHT_PERCENT`（技能40なら+20） |
| フレーズ加算 | 1件+10、上限+30 | `PHRASE_BONUS_EACH` / `PHRASE_BONUS_CAP` |
| 成功値の下限／上限 | 5／95 | `CHANCE_MIN` / `CHANCE_MAX` |
| 難度ペナルティ | 易0／並10／難20 | `Difficulty::penalty` |
| 初期技能値 | 話術40／威圧30（上限100） | `DEFAULT_SPEECH` / `DEFAULT_INTIMIDATION` / `SKILL_MAX` |
| 山賊を交渉（話術・並） | 初期値で成功値40%。関連: 山賊／通行料／裏の抜け道／追手からの逃亡 | `BANDIT_NEGOTIATE_CHECK` |
| 山賊を避ける（威圧・難） | 初期値で成功値25%。関連: 街道／この先／洞穴／裏の抜け道 | `BANDIT_AVOID_CHECK` |
| 仲間の勧誘（話術・難） | 初期値で成功値30%。関連フレーズは候補ごと | `COMPANION_RECRUIT_DIFFICULTY`, `COMPANION_CANDIDATES` |
| 交渉成功の通行料 | 15G（足りなければ全額） | `BANDIT_TOLL_GOLD` |
| 交渉・回避の失敗 | 戦闘に入る（追加の罰なし） | `resolve_event` |
| 勧誘の失敗 | 相手は去る（OneShotなので再出現しない） | 同上 |
| パーティ定員 | 4人（満員なら控えへ） | `PARTY_CAPACITY` |
| 仲間候補 | 旅の剣士カイ（HP34/MP4、忠実）、流れの薬師ユナ（HP22/MP18、臆病）。初期影響度50 | `COMPANION_CANDIDATES` |
| 行き倒れ（助ける） | やくそう1個を消費し、礼金30G・評判+1。やくそうが無ければ何も起きない | `DYING_TRAVELER_*` |
| 行き倒れ（見捨てる） | 評判−1 | 同上 |
| 検問 | ギルド免許があれば無料。無ければ通行税20G（評判−3以下は倍の40G）。払えなければ1日足止め | `CHECKPOINT_*` |
| 天候急変 | 所要日数+1 | `WEATHER_DELAY_DAYS` |

- 関連フレーズの「山賊」「通行料」「街道」「人を探している」などは、現状の会話で覚えられるものと覚えられないものが混在している。**手帳に入れる手段がまだ無いフレーズは加算されない**（`この先`・`洞穴`・`裏の抜け道`・`光のオーブ`・`冒険者ギルド`・`冒険者ギルド免許`・`封魔の迷宮`・出自由来の固定話題は入手できる）。山賊・通行料・街道を教える会話を足すかは要判断。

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
- 敗北時は従来どおり宿屋へ戻り、旅は打ち切る。**運賃は返金しない（りひにーが確定、2026-12-07）**。
- 検証: `cargo test -p glyphfall-core` 85件成功。`cargo check -p glyphfall --all-targets` 成功（app のテストはコンパイル確認のみで未実行）。

## 2026-12-02 の作業
- ブランチ `nightly/20261202`。M1 の残差分を実装（`encounter_multiplier` / `TravelPlan::encounter_probability`、`advance_day` で使用）。
- M3 の現状メモ: `TravelSimulation::advance_day` は既に `try_trigger_sudden_event` を呼び、app/src/town/input.rs の EncounterEvent で Bandit/WildAnimal のみ戦闘接続している。残りカテゴリ（仲間候補・行き倒れ・検問・天候）の扱いが M3 の中身。

## 詰まり
- **M3の残り（要判断ではなく今後の課題）**: 行き倒れの「話せればクエスト引き継ぎ」、クマの「避ける」選択、仲間候補を固有キャラとして増やす方法、山賊・通行料・街道を覚えられる会話の追加、技能の成長。いずれも今回は実装していない。
- **M4の未決**（2026-12-12 時点。1〜3は下の「解決済みの詰まり」へ移した）:
  1. 乙女発生率: ADR-0025 は世界観プリセットの1軸、ADR-0027 はプリセット非連動の独立項目。どちらにするか。現状は6軸に残し、時代・様式では変えない。
  2. 時代と様式が同じ項目を持つ場合の優先順位: **仮に「様式が勝つ」**とした（narrowpa は時代考証を気にしない、historical_fantasy は時代を踏襲、という仕様書の説明に合わせた）。確定してほしい。
  3. 名前付きプリセットの基準3種を「6軸すべて上書き」のままにするか、一部の軸だけ上書きにして時代・様式の差を残すか。現状は ADR-0025 の表どおり全上書き。
  4. JSON 保存: 6軸のキー名（仕様書の `literacyRate` 等にそろえるか、段階値で保存するか数値で保存するか）。`serde` / `serde_json` を追加してよいか。
  5. ゲームへの接続: 治安（襲撃率/日）は旅の姿勢別遭遇率（15/35/65%）とどう合成するか。馬車の耐久度が0になったら何が起きるか。
  6. 段階値→数値の対応（`GRADE_TABLE`）と基準値（`BASELINE_AXES`）の実際の値。
- 馬車の耐久度減衰（ADR-0026 Decision 3）は、値（`carriage_wear_per_day`）は用意できたが、上の5が決まるまで未接続。
- `cargo check -p glyphfall` は `libasound2-dev libudev-dev` を apt で入れれば夜間環境でも通る（依存取得済みの状態からは約50秒）。
- ADR-0026 は Status: Proposed のまま（変更していない）。

- **M4 決定1・3の具体化（2026-12-25 要判断）**:
  1. 乙女発生率を6軸から外すと、ADR-0025 の「V1.04幼馴染誘拐祭り版」（乙女発生率だけを突出させる名前付きプリセット）の置き場がなくなる。独立項目として `WorldSettings` に直接持たせ、V1.04 は「その独立項目を1.0にするプリセット」として残してよいか。JSON の `settings.damselEventsPerChapter` も `damselEventFrequency`（仕様書の段階値）に合わせるか。
  2. 名前付きプリセット（中央領・辺境・神権都市）で**どの軸を残し、どの軸を上書きするか**。ADR-0025 の表は6軸すべての値を持つので、「識字率と治安だけ上書き」のように軸を指定してほしい。
- **馬車耐久度・治安の app への接続**: 世界設定をゲーム側でどこに持つか（Bevy の Resource 等）と、馬車の耐久度の持ち主（所持品？旅ごとに新品？）が未決。core の関数は用意済み。

## 解決済みの詰まり
- **M4の要判断 1（ADR-0025 の6軸プリセットと時代／様式の関係）** — 2026-12-12 りひにー決定。3層で重ねる: 時代＋様式が6軸の値を決め、ADR-0025 のプリセット（V1.04幼馴染誘拐祭り版など）はその上に乗る名前付きの上書き、その上に国→地域→町の上書き。ADR-0025・0027 末尾に追記済み。
- **M4の要判断（時代と様式の関係）** — 2026-12-12 りひにー決定。`eraPreset` と `stylePreset` は独立した軸として併存し、任意の組み合わせを許す（例: narrowpa ＋ late_medieval／renaissance）。
- **M4の要判断 3（既定値が「低〜中」などで定まらない）** — 2026-12-12 りひにー決定。項目の全体像も具体値もまだ決めきれないので、先に仕組みを作る。段階値を仮の数値に置き換え、1つの表（`GRADE_TABLE`）にまとめて後から直しやすくし、項目も後から足しやすくする。値はすべて仮値。
- **旅の途中の戦闘で敗北したときの運賃** — 2026-12-07 りひにー決定。返金しない。

## 運用メモ
- 作業ブランチは固定名 `nightly-milestone-progress` の1本に積む（日付ブランチは廃止）。開始時に必ず `git fetch` して既存ブランチと PROGRESS.md を確認する。
