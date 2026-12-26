//! # インタラクション & オブジェクト操作アクション (ゲーム側)
//!
//! プレイヤー攻撃、AI パッケージ適用、アニメーション再生要求、
//! スクリプトテレポート要求のディスパッチを行う (Phase 3 Step 8 S8-3 で
//! `fo3_viewer` から移送)。
//!
//! 描画シーンと物理ワールドは所有せず、呼び出し側 (殻) から明示引数で
//! 受け取る (Step 9/10 のバックエンド trait 化の継ぎ目)。
//! フォーカス作動 (`perform_interact`) は UI モード状態の中核移送
//! (Step 8 S8-7) に合わせて本クレートへ移送した。殻への遷移要求は
//! [`InteractRequest`] で返す。ドア遷移の実処理
//! (`handle_door_transition`) はシーン再構築への結合が残るため、
//! `fo3_game` 側の `action` モジュールに残置する。
//!
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`

pub(crate) mod attack;
mod interact;
mod package;
mod playgroup;
mod teleport;

pub use attack::{
    perform_attack, perform_player_attack, perform_player_attack_with_posture,
    perform_player_attack_with_weapon,
};
pub use interact::{perform_interact, process_activation_requests, InteractRequest};
pub(crate) use interact::{build_npc_dialog_state, play_open_close_on_actor};
pub use package::{apply_active_package_idles, process_package_requests};
pub(crate) use package::load_first_clip;
pub use playgroup::process_playgroup_requests;
pub use teleport::{
    process_teleport_requests, resolve_teleport_destination, PlayerTeleport, PLAYER_REF_ID,
};

pub use package::{
    collect_package_idle_work, resolve_idle_kf_from_pack, resolve_idle_kf_from_pack_filtered,
    resolve_pack_for_actor,
};
