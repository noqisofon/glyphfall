# PROGRESS

夜間自動進行の記録。マイルストーンは上から順に1つずつ進める。

## マイルストーン状況
- [x] M1: ADR-0026 旅計画ロジック（core）— `TravelPlan` / `TravelTransport` / `TravelSimulation` は既存コミット b344f9d で実装済み。2026-12-02 に不足分（移動手段別の遭遇率倍率 徒歩1.0/馬0.8/馬車1.2）を追加し、テストも追加。`cargo test -p glyphfall-core` 82件成功。
- [x] M2: 暗転演出・旅計画UI（app）— b344f9d で実装済み（app/src/town/input.rs, ui/view.rs）。2026-12-04 に `cargo check -p glyphfall --all-targets` の成功を確認。
- [x] M3: ADR-0004 の創発イベントを旅シミュに接続（2026-12-06）。山賊の交渉・回避と仲間候補の加入は「スキル補正＋関連フレーズ加算」の成功値で判定。行き倒れ・検問・天候は叩き台どおり。方針は ADR-0004 末尾に追記済み。値はすべて仮値（下の一覧）。
- [ ] M4: 世界観プリセット（ADR-0025/0027）— **仕組みは完了、値は仮値**（2026-12-12）。ADR-0025 の6軸・5種の世界・差分保存・階層の上書き（2026-12-05）に加え、時代 `eraPreset`／様式 `stylePreset` と3層の重ね方を `core/src/world.rs` に実装。残りは JSON 保存とゲームへの接続（詰まりの「M4の未決」参照）。
- [x] M5: `box_chars` enum 化（2026-12-06）。`[F2]` で単線→二重線→太線を切り替え。`cargo check` まで確認、**画面表示は未確認**。
- [x] M6: CRT風スキャンライン（2026-12-07）。`app/src/ui/scanline.rs`＋`scanline.wgsl`。Core2d のトーンマップ後にカスタムポストプロセスパスを挿入し、暗線と周辺減光を重ねる。`[F3]` で入切。`cargo check -p glyphfall --all-targets` 成功。**実際の画面表示・シェーダーの実行は未確認**。

## 次にやること
- 手元で `cargo run -p glyphfall` し、`[F3]` でスキャンラインが入切できるか、字が読みにくくないか確認する。濃さ・周期・周辺減光は `ui/scanline.rs` の `DEFAULT_*`（仮値: 0.22 / 3px / 0.35）。
- M4 の未決（下の詰まり）に回答があれば、JSON 保存・ゲームへの接続を実装する。回答がなくても `GRADE_TABLE` 等の仮値の調整は不要（りひにーが値を決めるまで据え置き）。
- 旅イベントの手動確認: 大胆に・徒歩で出発して突発イベントを出し、[1][2][3]の選択と成功率表示を見る。
- りひにーが手元で旅の山賊戦を確認する: (1) 勝利後に暗転旅画面へ戻り日数が1日進む (2) 逃走後も同様に戻る (3) 戦闘の魔物が出発地の街に引っ張られない。
- 手元で `cargo run -p glyphfall` し、`[F2]` で3種の枠が切れ目なく表示されるか確認する。

## 2026-12-21 の作業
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
- **姿勢「慎重に」の所要日数**: ADR-0026 は「低リスク・長旅」だが、現実装・既存テストは慎重＝基準日数（普通と同じ）。長旅にする加算日数がADRに無いため未変更。要判断（例: +1日）。
- ADR-0026 は Status: Proposed のまま（変更していない）。

## 解決済みの詰まり
- **M4の要判断 1（ADR-0025 の6軸プリセットと時代／様式の関係）** — 2026-12-12 りひにー決定。3層で重ねる: 時代＋様式が6軸の値を決め、ADR-0025 のプリセット（V1.04幼馴染誘拐祭り版など）はその上に乗る名前付きの上書き、その上に国→地域→町の上書き。ADR-0025・0027 末尾に追記済み。
- **M4の要判断（時代と様式の関係）** — 2026-12-12 りひにー決定。`eraPreset` と `stylePreset` は独立した軸として併存し、任意の組み合わせを許す（例: narrowpa ＋ late_medieval／renaissance）。
- **M4の要判断 3（既定値が「低〜中」などで定まらない）** — 2026-12-12 りひにー決定。項目の全体像も具体値もまだ決めきれないので、先に仕組みを作る。段階値を仮の数値に置き換え、1つの表（`GRADE_TABLE`）にまとめて後から直しやすくし、項目も後から足しやすくする。値はすべて仮値。
- **旅の途中の戦闘で敗北したときの運賃** — 2026-12-07 りひにー決定。返金しない。

## 運用メモ
- 作業ブランチは固定名 `nightly-milestone-progress` の1本に積む（日付ブランチは廃止）。開始時に必ず `git fetch` して既存ブランチと PROGRESS.md を確認する。
