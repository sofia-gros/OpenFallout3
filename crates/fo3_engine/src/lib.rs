//! ゲーム実行状態の中核クレート (Phase 3 Step 8 で新設)。
//!
//! 従来はビューアー (`fo3_viewer`) の `ViewerState` に、ウィンドウや GPU
//! 資源などの提示状態とゲーム実行状態が混在していた。本クレートはその
//! うちゲーム実行状態を [`GameState`] として切り出す。分離の目的は
//! ビューアーを残すことではなく、ゲームに必要なものを全部エンジン側へ
//! 取り出し、最終段で新しいゲーム exe を入り口にして `fo3_viewer` を
//! 削除することである (2026-12-14 オーナー決定)。
//! 分離の段取りは `~/workspace/openfallout3/STEP8-PLAN.md` を参照。
//!
//! 本クレートは winit に依存しない。wgpu 型は `fo3_render` 経由の
//! 列挙された継ぎ目に限る (Step 8 の完了条件)。

pub mod actor_state;
pub mod ai;
#[cfg(test)]
mod ai_tests;

use fo3_esm::EsmMasterContext;
use fo3_vfs::VfsManager;
use std::collections::HashMap;
use std::sync::Arc;

/// ゲーム実行状態の中核。スクリプト VM・マスターデータ・ワールド登録簿
/// など、描画やウィンドウに依存しない実行時状態を保持する。
///
/// Step 8 の S8-1 では、型が本クレートから参照できるフィールドのみを
/// `ViewerState` から移した。S8-2 で `AiManager` (とその依存である
/// `actor_state`) の型定義を本クレートへ移送し、`ai` フィールドとして
/// 編入した。`CombatResolver` など残りの `fo3_viewer` 内定義型の
/// フィールドは、型定義そのものの移送段 (S8-3 以降) で順次ここへ
/// 編入する (循環依存を避けるため)。
pub struct GameState {
    /// スクリプト仮想マシン (クエスト・オブジェクトスクリプトの実行状態)。
    pub vm: fo3_script::ScriptVm,
    /// スクリプトイベント配信器。
    pub dispatcher: fo3_script::EventDispatcher,
    /// 解析済みマスターレコード群 (Fallout3.esm 等)。
    pub master_context: Arc<EsmMasterContext>,
    /// BSA / loose file の探索インデックス。
    pub vfs: VfsManager,
    /// ゲームデータディレクトリ (Data フォルダ) のパス。
    pub data_dir: String,
    /// ナビメッシュグラフ (経路探索用)。
    pub nav_graph: fo3_navigation::NavGraph,
    /// マーカー名 → (位置, 回転) の登録簿。
    pub markers: HashMap<String, (glam::Vec3, glam::Vec3)>,
    /// セル FormID → そのセルが登録したマーカーキー一覧。
    /// セルアンロード時にマーカーを一緒に除去するために使う。
    pub markers_by_cell: HashMap<u32, Vec<String>>,
    /// セル FormID → そのセルに属する全 REFR の FormID 一覧。
    /// セルアンロード時に RefrBinding を漏れなく除去するために使う。
    pub refrs_by_cell: HashMap<u32, Vec<u32>>,
    /// 全画面フェードエフェクト色 (暗転・ホワイトアウト用)
    pub screen_fade_color: [f32; 4],
    /// 全画面フェードエフェクトの不透明度 (0.0=透明, 1.0=完全不透明)
    pub screen_fade_alpha: f32,
    /// レンダリングフレーム総数
    pub frame_count: u64,
    /// AI パッケージ評価の管理状態 (S8-2 で `ViewerState` から編入)。
    pub ai: ai::AiManager,
}
