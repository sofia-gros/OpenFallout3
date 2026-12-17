//! 出荷メニュー XML から画面を合成するタイル描画エンジン。
//!
//! Fallout 3 本家のメニューは、緑枠の手描きではなく `menus\*.xml` の
//! タイル定義 (rect/image/text/hotrect + トレイト式) をエンジンが毎
//! フレーム評価して合成する宣言的 UI である。本モジュールはその方式を
//! 出荷データの実測規則で再実装する (設計: `MENU-RENDERER-DESIGN.md`)。
//!
//! 構成:
//! - `xml`: コーパス文法のパーサ (include 展開、エンティティ記号保持)
//! - `eval`: トレイト評価 (全演算子・全参照ソース) とレイアウト
//! - `fontset`: 出荷 .fnt の実測メトリクスとテキスト配置
//! - `render`: 描画リスト生成と既存 `TextBatch` への変換
//!
//! 既存 `ui_xml` は会話メニュー向けプロトタイプ (式演算子不足・
//! globals 埋め込み値の誤り等) であり、移行完了まで残置する。

pub mod eval;
pub mod fontset;
pub mod render;
pub mod strings;
pub mod strings_data;
pub mod xml;

pub use eval::{EvalEnv, Evaluator, ScreenEnv, TileBox, TileTree, Value};
pub use fontset::{FontSet, TileFont};
pub use render::{build_draw_list, emit_batch, DrawGlyph, DrawItem};
pub use strings::{StringTable, SystemPalette};
pub use xml::{parse_menu_document, RawTile};

use crate::ui_xml::TextureAtlas;
use std::collections::HashMap;

/// 1 メニュー分の読み込み済みタイル定義。
pub struct TileMenu {
    tree: TileTree,
    globals: TileTree,
    /// 動的トレイト (タイルのインデックス, トレイト名, 値)。
    dynamics: Vec<(usize, String, Value)>,
}

impl TileMenu {
    /// メニュー XML と globals.xml から構築する。
    /// `resolver`: include の src からフラグメント XML を引く関数。
    pub fn load(
        menu_xml: &str,
        globals_xml: &str,
        resolver: &dyn Fn(&str) -> Option<String>,
    ) -> Option<TileMenu> {
        let raw = parse_menu_document(menu_xml, resolver)?;
        let globals_raw = parse_menu_document(globals_xml, resolver)?;
        Some(TileMenu {
            tree: TileTree::build(&raw),
            globals: TileTree::build(&globals_raw),
            dynamics: Vec::new(),
        })
    }

    /// コード側の動的トレイトを登録する (毎フレームの描画前に呼ぶ)。
    pub fn set_dynamic(&mut self, tile_name: &str, trait_name: &str, value: Value) {
        if let Some(idx) = self.tree.find_by_name(tile_name) {
            self.dynamics.push((idx, trait_name.to_string(), value));
        }
    }

    /// タイルのインデックス指定で動的トレイトを登録する
    /// (テンプレート実体は同名タイルが複数になるため名前では引けない)。
    pub fn set_dynamic_at(&mut self, tile: usize, trait_name: &str, value: Value) {
        self.dynamics.push((tile, trait_name.to_string(), value));
    }

    pub fn clear_dynamics(&mut self) {
        self.dynamics.clear();
    }

    /// テンプレートの中身を指定タイルの子として複製する
    /// (リスト項目・コード生成タイルの実体化)。複製した各部分木の
    /// ルートのインデックスを返す。
    pub fn instantiate(&mut self, template_name: &str, parent_name: &str) -> Vec<usize> {
        self.tree.instantiate_template(template_name, parent_name)
    }

    /// 名前指定タイルのインデックス (測定・検証用)。
    pub fn tile_index(&self, name: &str) -> Option<usize> {
        self.tree.find_by_name(name)
    }

    /// 評価器を構築する (動的トレイト適用済み)。
    pub fn evaluator<'a>(&'a mut self, env: &'a EvalEnv<'a>) -> Evaluator<'a> {
        let mut ev = Evaluator::new(&self.tree, &self.globals, env);
        for (tile, trait_name, value) in &self.dynamics {
            ev.set_dynamic_idx(*tile, trait_name, value.clone());
        }
        ev
    }

    /// ルートタイルのトレイト (フェード秒数等の取得用)。
    pub fn root_trait_num(&mut self, env: &EvalEnv, name: &str) -> f32 {
        let root = self.tree.root;
        let mut ev = self.evaluator(env);
        ev.trait_num(root, name)
    }

    /// 描画リストを構築する。`fade` はメニュー全体のフェード係数。
    pub fn draw(
        &mut self,
        env: &EvalEnv,
        atlas: Option<&TextureAtlas>,
        fade: f32,
    ) -> Vec<DrawItem> {
        let mut ev = self.evaluator(env);
        build_draw_list(&mut ev, atlas, fade)
    }

    /// 名前指定タイルの矩形 (測定・検証用)。
    pub fn tile_box(&mut self, env: &EvalEnv, name: &str) -> Option<TileBox> {
        let idx = self.tree.find_by_name(name)?;
        self.tile_box_at(env, idx)
    }

    /// インデックス指定タイルの矩形 (測定・検証用)。テンプレート
    /// 実体は同名タイルが複数になるため名前では引けない。
    pub fn tile_box_at(&mut self, env: &EvalEnv, idx: usize) -> Option<TileBox> {
        let mut ev = self.evaluator(env);
        let layout = ev.layout_all();
        layout.get(idx).copied()
    }

    /// インデックス指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num_at(&mut self, env: &EvalEnv, idx: usize, name: &str) -> Option<f32> {
        let mut ev = self.evaluator(env);
        Some(ev.trait_num(idx, name))
    }

    /// インデックス指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string_at(&mut self, env: &EvalEnv, idx: usize, name: &str) -> Option<String> {
        let mut ev = self.evaluator(env);
        Some(ev.trait_string(idx, name))
    }

    /// 名前指定タイルの文字列トレイト (測定・検証用)。
    pub fn tile_trait_string(&mut self, env: &EvalEnv, tile: &str, name: &str) -> Option<String> {
        let idx = self.tree.find_by_name(tile)?;
        let mut ev = self.evaluator(env);
        Some(ev.trait_string(idx, name))
    }

    /// 名前指定タイルの数値トレイト (測定・検証用)。
    pub fn tile_trait_num(&mut self, env: &EvalEnv, tile: &str, name: &str) -> Option<f32> {
        let idx = self.tree.find_by_name(tile)?;
        let mut ev = self.evaluator(env);
        Some(ev.trait_num(idx, name))
    }
}

/// 空の io トレイト表 (コード供給トレイトが無いメニュー用)。
pub fn empty_io() -> HashMap<String, Value> {
    HashMap::new()
}
