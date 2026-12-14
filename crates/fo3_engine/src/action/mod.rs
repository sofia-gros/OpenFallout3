//! # インタラクション & オブジェクト操作アクション (ゲーム側)
//!
//! プレイヤー攻撃、AI パッケージ適用、アニメーション再生要求、
//! スクリプトテレポート要求のディスパッチを行う (Phase 3 Step 8 S8-3 で
//! `fo3_viewer` から移送)。
//!
//! 描画シーンと物理ワールドは所有せず、呼び出し側 (殻) から明示引数で
//! 受け取る (Step 9/10 のバックエンド trait 化の継ぎ目)。
//! ドア遷移 (`handle_door_transition`) とフォーカス作動
//! (`perform_interact`) は、シーン再構築 (Step 8 S8-5) と UI モード
//! 状態 (Step 8 S8-7) への結合が残るため、当面 `fo3_viewer` 側の
//! `action` モジュールに残置する。
//!
//! 参照元:
//! - Gamebryo 2.6 セル遷移 & `references/openmw/components/esm4/loadrefr.cpp:103-127`
//! - `references/openmw/components/esm4/loaddial.hpp`, `loadinfo.hpp`

mod attack;
mod package;
mod playgroup;
mod teleport;

pub use attack::{perform_attack, perform_player_attack};
pub use package::{apply_active_package_idles, process_package_requests};
pub use playgroup::process_playgroup_requests;
pub use teleport::{process_teleport_requests, PlayerTeleport};

pub use package::{
    collect_package_idle_work, resolve_idle_kf_from_pack, resolve_pack_for_actor,
};
