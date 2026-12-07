//! # fo3_ui — インタラクション UI の挙動モデル (Phase 11c)
//!
//! 原典 Fallout3.exe v1.7.0.3 の、ロックピック / ターミナルハッキング /
//! 売買・コンテナ / INI 設定 / XInput ゲームパッドのデータ・ロジック層を
//! バイナリ解析 (Ghidra) と実データから再構成したクレート。
//! 画面描画 (タイル XML 系) はビューア側の領分で、本クレートは
//! 挙動モデルに徹する。
//!
//! 根拠となる原典関数:
//! - ロックピック: `FUN_0041cda0` / `FUN_0041cdf0` (バンド)、
//!   `FUN_0065be50` (開始・ゲート)、`FUN_005851e0` (Force Lock)、
//!   `FUN_0065b860` (甘い位置)、`FUN_0065aef0` (停止角)、
//!   `FUN_0065c280` (状態機械)
//! - ハッキング: `FUN_004a8bb0` (ティア)、`FUN_004a8c50` (単語長)、
//!   `FUN_00642440` (単語数)、`FUN_00640d70` (単語選択・辞書)、
//!   `FUN_0063f7b0` (likeness)、`FUN_006404e0` (試行回数)
//! - 売買: `FUN_005854e0` (スキル係数)、`FUN_00585530` / `FUN_005855b0`
//!   (商人側係数)、`FUN_0047d610` (価格合成)、`FUN_005844d0`
//!   (コンディション曲線)、`FUN_00585020` (付呪価値)、`FUN_0044a250` (丸め)
//! - INI: exe 文字列から抽出した (section, key) 1,134 件のセンサスと
//!   実 Fallout_default.ini が [`ini`] の登録簿・既定値表の根拠
//! - ゲームパッド: XINPUT1_3.DLL の XInputGetState/XInputSetState と
//!   FalloutPrefs.ini [Controls] のパッドコード
//!
//! GMST の解決規則は `fo3_combat` と同じ二層 (ESM の GMST レコード優先、
//! 無ければ exe 静的デフォルト) で、[`UiSettings`] が担う。
//!
//! ## Seam 台帳 (未接続・モデル化箇所。捏造ではなく明示する)
//! - S1 `S-sweet-tile`: 甘い位置の中心と停止角は原典では
//!   lockpick_menu.xml のタイル空間で決まる。本モデルは [0, 1] 正規化
//!   空間で同じ決定構造 (範囲内 = 90 度、外 = 線形フォールオフ) を再現する。
//! - S2 `S-break-divisor`: 拘束時の体力ドレイン除数は `FUN_00401eb0` の
//!   指す float で、呼び出し側文脈からは同定できない。名前と値が一致する
//!   fPickBreakSecs を採用する。
//! - S3 `S-leveled-rng`: leveled 端末のティア上乗せが使う RNG
//!   (`FUN_006f4cd0`) の値域は未確定。式はリスティング通りで、
//!   生の RNG 値を入力として受ける。
//! - S4 `S-hack-sampler`: 単語選択の走査順と試行回数 minimax の再帰の
//!   細部はモデル化した。制約系 (重複排除、likeness ヒストグラム上限、
//!   パスワード一様抽選) と `max(4, bound)` は原典通り。
//! - S5 `S-bracket-odds`: ブラケットトリックの結果選択 (ダッド除去 /
//!   アローワンス回復) の確率はクリックハンドラ未分解のため未確定。
//! - S6 `S-barter-actor`: 商人側係数 (`FUN_00585530` / `FUN_005855b0`) に
//!   渡る Barter AV のアクター (商人かプレイヤーか) と、`FUN_0047d610`
//!   の分岐方向 (購入/売却) は、表示専用の呼び出し側からは確定しない。
//!   式そのものはリスティングで確定している。
//! - S7 `S-price-hook`: 価格合成中のスクリプトイベントフック
//!   (`FUN_00543420`, 引数 0x11) は未モデル化。価格はフック前の値。
//! - S8 `S-pad-table`: パッドコード -> 物理入力の対応は、オーナーの実
//!   FalloutPrefs.ini の割当てと FO3 の 360 レイアウトからの再構成。
//! - S9 `S-unconsumed-gmst`: fLockTrapGoOff* / fLockPickBreak* /
//!   fPickSpring* / fPickNum* / fBarterHaggle* は原典内に消費者が
//!   見つからない。設定表に実測値を載せるに留め、挙動は発明しない。

pub mod barter;
pub mod container;
pub mod conv;
pub mod gamepad;
pub mod hacking;
pub mod hk_string_ptr;
pub mod ini;
pub mod ini_registry;
pub mod lockpick;
pub mod registered_float_settings;
pub mod rng;
pub mod setting_collection;
pub mod settings;
pub mod token_reader;
pub mod array_ops;
pub mod delegation;
pub mod filter_list;
pub mod list_destroy;
pub mod navigation;
pub mod registration;
pub mod reindex;
pub mod scroll;
pub mod select_scroll;
pub mod selection;
pub mod small_ops;
pub mod sort_array;
pub mod tile_state;
pub mod wv_b14;
pub mod vv123_660000;

pub use barter::{
    appraised_value, barter_price, condition_adjusted_value, enchanted_value,
    merchant_buy_factor, merchant_gold_with_master_trader, merchant_sell_factor, round_price,
    skill_factors, PriceBranch, PriceInput,
};
pub use container::{Container, ItemStack, LockState, TakeOutcome, TransferError};
pub use gamepad::{PadSource, Rumble, XInputStateRaw};
pub use hacking::{
    attempts_for, attempts_for_matrix, build_hacking_menu, candidates_of_length, difficulty_tier,
    input_char_ms, input_char_ms_with_seams, likeness, likeness_matrix, parse_dictionary,
    select_words, word_count, word_count_with_seams, word_length, HackState, HackingMenuBuild,
    HackingMenuHost, HackingSession, HackingSkillGate, GuessOutcome, TrickOutcome, WordCountSeams,
    WordSelection,
};
pub use hk_string_ptr::HkStringPtr;
pub use ini::{
    controls_bindings, count_referenced, decode_binding, default_value, hacking_skill_gate,
    pad_preferences, referenced_by_binary, ControlBinding, IniDocument, PadPreferences,
};
pub use lockpick::{
    band_max_level, force_lock_chance, force_lock_roll, gate, lock_band, menu_band, open_lock_menu,
    pad_analog, pick_move, required_skill, setup_sweet_spot, xp_reward, BandSetup, LockGate,
    LockMenuHost, LockMenuLoad, LockMenuTables, LockpickEvent, LockpickSession, LockpickState,
    OpenOutcome, PickMoveInput, PickMoveResult, PickMoveSeams, SegmentSpan, SegmentTile, SweetSpot,
    ThresholdSound, TickFrame, TickOutcome,
};
pub use rng::{GlobalRng, ScriptedRng, UiRng, XorShiftRng};
pub use settings::UiSettings;
pub use token_reader::{
    parse_float, parse_unsigned, read_byte_value, skip_whitespace, SliceTokenStream, TokenReader,
    TokenStream,
};
pub use setting_collection::{
    ensure_setting_collection, lookup_registered_setting, run_setting_exit_cleanups, GameSetting,
    SettingCollection, FIFTH_BLOCK_SETTINGS, FIRST_BLOCK_SETTINGS, FOURTH_BLOCK_SETTINGS, SECOND_BLOCK_SETTINGS,
    EIGHTH_BLOCK_SETTINGS, ELEVENTH_BLOCK_SETTINGS, NINTH_BLOCK_SETTINGS, TENTH_BLOCK_SETTINGS, SEVENTH_BLOCK_SETTINGS, SIXTH_BLOCK_SETTINGS, THIRD_BLOCK_SETTINGS, TWELFTH_BLOCK_SETTINGS, THIRTEENTH_BLOCK_SETTINGS, FOURTEENTH_BLOCK_SETTINGS, FIFTEENTH_BLOCK_SETTINGS, SIXTEENTH_BLOCK_SETTINGS, SEVENTEENTH_BLOCK_SETTINGS, EIGHTEENTH_BLOCK_SETTINGS, NINETEENTH_BLOCK_SETTINGS, TWENTIETH_BLOCK_SETTINGS, TWENTY_FIRST_BLOCK_SETTINGS, TWENTY_SECOND_BLOCK_SETTINGS, TWENTY_THIRD_BLOCK_SETTINGS, TWENTY_FOURTH_BLOCK_SETTINGS, TWENTY_FIFTH_BLOCK_SETTINGS, TWENTY_SIXTH_BLOCK_SETTINGS, TWENTY_SEVENTH_BLOCK_SETTINGS, TWENTY_EIGHTH_BLOCK_SETTINGS, TWENTY_NINTH_BLOCK_SETTINGS, THIRTIETH_BLOCK_SETTINGS, THIRTY_FIRST_BLOCK_SETTINGS, THIRTY_SECOND_BLOCK_SETTINGS, THIRTY_THIRD_BLOCK_SETTINGS, THIRTY_FOURTH_BLOCK_SETTINGS, THIRTY_FIFTH_BLOCK_SETTINGS, THIRTY_SIXTH_BLOCK_SETTINGS, THIRTY_SEVENTH_BLOCK_SETTINGS, THIRTY_EIGHTH_BLOCK_SETTINGS, THIRTY_NINTH_BLOCK_SETTINGS, FORTIETH_BLOCK_SETTINGS, FORTY_FIRST_BLOCK_SETTINGS, FORTY_SECOND_BLOCK_SETTINGS, FORTY_THIRD_BLOCK_SETTINGS, FORTY_FOURTH_BLOCK_SETTINGS, FORTY_FIFTH_BLOCK_SETTINGS, FORTY_SIXTH_BLOCK_SETTINGS, FORTY_SEVENTH_BLOCK_SETTINGS, FORTY_EIGHTH_BLOCK_SETTINGS, FORTY_NINTH_BLOCK_SETTINGS, FIFTIETH_BLOCK_SETTINGS, FIFTY_FIRST_BLOCK_SETTINGS, FIFTY_SECOND_BLOCK_SETTINGS, FIFTY_THIRD_BLOCK_SETTINGS, FIFTY_FOURTH_BLOCK_SETTINGS, FIFTY_FIFTH_BLOCK_SETTINGS,
    SETTING_COLLECTION_BUCKET_COUNT,
};
pub mod tile_accessors;
pub mod menu_accessors;
pub mod display_accessors; 
pub mod nw_b111_cmp;
pub mod nw_b111_core;
pub mod nw_b111_extra;
pub mod nw_b111_traits;
pub mod wv_b20_rangeset;
pub mod vv112_640000;
#[cfg(test)]
mod nw_b111_tests;
pub mod b116_a;
pub mod b116_b;
pub mod b116_c;
pub mod b116_d;
pub mod identified_id7;
