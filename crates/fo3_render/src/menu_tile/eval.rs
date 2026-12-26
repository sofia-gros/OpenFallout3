//! タイルトレイトの評価器とレイアウト。
//!
//! 参照元 (出荷データ実測, 2026-12-16):
//! - 式は演算子列の左結合評価。`onlyif` / `onlyifnot` は直前の演算子の
//!   適用を条件で開閉する (`menus/prefabs/text_box.xml` の `_line_alpha`
//!   = 128 + (127 onlyif target)、`width` = 子幅 + (_horbuf onlyif
//!   _fixedwidth==0) + _fixedwidth の形が根拠)。
//! - 演算子は入れ子式を本体に持ちうる (`<add><copy>11</copy>
//!   <onlyif>…</onlyif></add>`)。入れ子式が末尾の onlyif で棄却された
//!   場合、外側の演算子は適用されない。
//! - `trait` 名が `_` で終わる copy は、蓄積値を整数化して名前に
//!   連結する動的参照 (`_filename_` + 番号 → `_filename_3`)。
//! - (x, y) は justify のアンカー点。矩形左端 = アンカー −
//!   (左寄せ 0 / 中央 幅/2 / 右寄せ 幅) (`text_box.xml` の x 式と
//!   texteditmenu のプロンプト配置・実機写真が根拠)。
//! - テキストタイルの寸法はフォント実測 (幅 = 送り幅合計、
//!   高さ = 行高 × 行数)。locus な親が子の座標原点になる。

use std::collections::{HashMap, HashSet};

use super::fontset::FontSet;
use super::xml::{Op, OpBody, RawTile, TileKind, TraitExpr, TraitValue};

/// 評価値。
#[derive(Clone, PartialEq, Debug)]
pub enum Value {
    Num(f32),
    Text(String),
    /// `&名前;` (記号保持)。
    Entity(String),
}

/// エンティティの数値解釈 (データから確定するもののみ)。
/// 未知のエンティティは 0 とする (対応表は exe 側、シーム S-GUI-7)。
fn entity_number(name: &str) -> f32 {
    match name {
        "true" => 1.0,
        "false" => 0.0,
        "left" => 0.0,
        "center" => 1.0,
        "right" => 2.0,
        "scale" => 1.0,
        _ => 0.0,
    }
}

impl Value {
    pub fn as_num(&self) -> f32 {
        match self {
            Value::Num(v) => *v,
            Value::Entity(name) => entity_number(name),
            Value::Text(s) => s.trim().parse().unwrap_or(0.0),
        }
    }

    pub fn as_text(&self) -> String {
        match self {
            Value::Num(v) => {
                if *v == v.trunc() && v.abs() < 1e15 {
                    format!("{}", *v as i64)
                } else {
                    format!("{v}")
                }
            }
            Value::Text(s) => s.clone(),
            Value::Entity(name) => format!("&{name};"),
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            // 文字列トレイトは「空でない」ことが真 (text_box の
            // _PCButtonText による PCShortcutLabel 表示条件が根拠)。
            Value::Text(s) => !s.is_empty(),
            _ => self.as_num() != 0.0,
        }
    }
}

fn trait_const_value(v: &TraitValue) -> Value {
    match v {
        TraitValue::Number(n) => Value::Num(*n),
        TraitValue::Text(s) => Value::Text(s.clone()),
        TraitValue::Entity(name) => Value::Entity(name.clone()),
    }
}

/// screen() が供給する実行時トレイト。
#[derive(Clone, Copy, Debug)]
pub struct ScreenEnv {
    pub width: f32,
    pub height: f32,
    pub cropx: f32,
    pub cropy: f32,
    /// 解像度換算係数 (数値定義は exe 側、シーム S-GUI-11)。
    pub resolutionconverter: f32,
}

/// 評価環境 (殻が供給する実行時データ)。
pub struct EvalEnv<'a> {
    pub screen: ScreenEnv,
    pub fonts: &'a FontSet,
    /// `&-sX;` の解決表 (キー = `sX`。実体は exe 側、シーム S-GUI-8)。
    pub strings: &'a HashMap<String, String>,
    /// systemcolor 名 → RGB (0..1)。実値は exe/INI 側、シーム S-GUI-9。
    pub palette: &'a HashMap<String, [f32; 3]>,
    /// io() ソース (コード供給トレイト)。
    pub io: &'a HashMap<String, Value>,
}

/// アリーナ形式のタイルツリー。
pub struct TileTree {
    pub tiles: Vec<TileNode>,
    pub root: usize,
}

#[derive(Clone)]
pub struct TileNode {
    pub kind: TileKind,
    pub name: String,
    pub traits: Vec<(String, TraitExpr)>,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}

impl TileTree {
    pub fn build(raw: &RawTile) -> Self {
        let mut tree = TileTree {
            tiles: Vec::new(),
            root: 0,
        };
        tree.root = tree.push(raw, None);
        tree
    }

    fn push(&mut self, raw: &RawTile, parent: Option<usize>) -> usize {
        let idx = self.tiles.len();
        self.tiles.push(TileNode {
            kind: raw.kind,
            name: raw.name.clone(),
            traits: raw.traits.clone(),
            parent,
            children: Vec::new(),
        });
        let mut child_idxs = Vec::new();
        for child in &raw.children {
            child_idxs.push(self.push(child, Some(idx)));
        }
        self.tiles[idx].children = child_idxs;
        idx
    }

    pub fn find_by_name(&self, name: &str) -> Option<usize> {
        self.tiles.iter().position(|t| t.name == name)
    }

    /// テンプレート (定義専用タイル) の中身を、指定タイルの子として
    /// 複製する。原典ではコードが `<template>` から実体を生成して
    /// リスト等の親へ差し込む (message_menu.xml の MM_ButtonTemplate、
    /// hudtemplates.xml の template_reticle_center 等)。
    /// 複製した各部分木のルートのインデックスを返す。
    pub fn instantiate_template(&mut self, template_name: &str, parent_name: &str) -> Vec<usize> {
        let Some(tpl) = self
            .tiles
            .iter()
            .position(|t| t.kind == TileKind::Template && t.name == template_name)
        else {
            return Vec::new();
        };
        let Some(parent) = self.find_by_name(parent_name) else {
            return Vec::new();
        };
        let children = self.tiles[tpl].children.clone();
        let mut roots = Vec::new();
        for child in children {
            let idx = self.clone_subtree(child, Some(parent));
            self.tiles[parent].children.push(idx);
            roots.push(idx);
        }
        roots
    }

    fn clone_subtree(&mut self, src: usize, parent: Option<usize>) -> usize {
        let node = self.tiles[src].clone();
        let idx = self.tiles.len();
        self.tiles.push(TileNode {
            kind: node.kind,
            name: node.name.clone(),
            traits: node.traits.clone(),
            parent,
            children: Vec::new(),
        });
        let mut child_idxs = Vec::new();
        for c in node.children {
            child_idxs.push(self.clone_subtree(c, Some(idx)));
        }
        self.tiles[idx].children = child_idxs;
        idx
    }

    fn child_named(&self, tile: usize, name: &str) -> Option<usize> {
        self.tiles[tile]
            .children
            .iter()
            .copied()
            .find(|&c| self.tiles[c].name == name)
    }
}

enum Source {
    Screen,
    Globals,
    Io,
    Tile(usize),
}

/// 1 フレーム分の評価器。動的トレイト (コード供給値) を保持する。
pub struct Evaluator<'a> {
    pub tree: &'a TileTree,
    /// globals.xml の Strings rect を根とする木。
    pub globals: &'a TileTree,
    pub env: &'a EvalEnv<'a>,
    dynamics: HashMap<(usize, String), Value>,
    cache: HashMap<(usize, String), Value>,
    visiting: HashSet<(usize, String)>,
}

impl<'a> Evaluator<'a> {
    pub fn new(tree: &'a TileTree, globals: &'a TileTree, env: &'a EvalEnv<'a>) -> Self {
        Self {
            tree,
            globals,
            env,
            dynamics: HashMap::new(),
            cache: HashMap::new(),
            visiting: HashSet::new(),
        }
    }

    /// コード側の動的トレイトを設定する (mouseover / string 等)。
    pub fn set_dynamic(&mut self, tile_name: &str, trait_name: &str, value: Value) {
        if let Some(idx) = self.tree.find_by_name(tile_name) {
            self.set_dynamic_idx(idx, trait_name, value);
        }
    }

    /// タイルのインデックス指定で動的トレイトを設定する
    /// (テンプレート実体は同名タイルが複数になるため名前では引けない)。
    pub fn set_dynamic_idx(&mut self, tile: usize, trait_name: &str, value: Value) {
        self.dynamics
            .insert((tile, trait_name.to_string()), value);
        self.cache.clear();
    }

    pub fn has_trait(&self, tile: usize, name: &str) -> bool {
        self.dynamics.contains_key(&(tile, name.to_string()))
            || self.tree.tiles[tile]
                .traits
                .iter()
                .rev()
                .any(|(n, _)| n == name)
    }

    pub fn trait_num(&mut self, tile: usize, name: &str) -> f32 {
        self.eval_trait(tile, name).as_num()
    }

    /// 文字列トレイトを `&-sX;` 解決済みの文字列として得る。
    pub fn trait_string(&mut self, tile: usize, name: &str) -> String {
        let v = self.eval_trait(tile, name);
        match v {
            Value::Entity(ent) if ent.starts_with("-s") => self
                .env
                .strings
                .get(&ent[1..])
                .cloned()
                .unwrap_or_else(|| format!("&{ent};")),
            other => resolve_string_refs(&other.as_text(), self.env.strings),
        }
    }

    /// トレイトを評価する (動的値 → XML 定義 (後勝ち) → 既定値)。
    pub fn eval_trait(&mut self, tile: usize, name: &str) -> Value {
        let key = (tile, name.to_string());
        if let Some(v) = self.cache.get(&key) {
            return v.clone();
        }
        if self.visiting.contains(&key) {
            // 循環参照は 0 で断つ (コーパスの式はトレイト単位で非循環)。
            return Value::Num(0.0);
        }
        let dynamic = self.dynamics.get(&key).cloned();
        self.visiting.insert(key.clone());
        let expr = self
            .tree
            .tiles[tile]
            .traits
            .iter()
            .rev()
            .find(|(n, _)| n == name)
            .map(|(_, e)| e.clone());
        // 動的値 (コード供給値) と XML 定義の合成規則:
        // - XML が定数、または定義が無い: 動的値がそのまま勝つ
        //   (`<width></width> <!-- Set in code -->` の空定義が根拠)。
        // - XML が演算子列: 動的値を蓄積値の種として式を評価する。
        //   MM_ButtonList の height `<min> 420 </min>` のように、
        //   コードが決めた内容量を XML 側の式がクランプする形が
        //   出荷プレハブの規約 (list_box.xml の "Set in code" 群)。
        //   copy で始まる式では種は自然に破棄される。
        // 式が末尾の onlyif で全棄却された場合 (eval が None)、式は
        // 「適用されなかった」ものとして種の値がそのまま残る
        // (動的値があればそれ、無ければ 0)。トレイト既定値へ
        // 落としてはならない: 出荷コーパスの
        // `<alpha><copy> 255 </copy><onlyif>条件</onlyif></alpha>`
        // (ホバー時のみ表示する慣用句。race_sex_menu.xml の
        // RSM_list_item 等) は、棄却 = alpha 0 でなければ
        // 全行にハイライトが出て原典と一致しない。
        let value = match (dynamic, expr) {
            (Some(d), Some(TraitExpr::Ops(ops))) => self
                .eval_ops_seeded(tile, &ops, d.clone())
                .unwrap_or(d),
            (Some(d), _) => d,
            (None, Some(TraitExpr::Const(v))) => trait_const_value(&v),
            (None, Some(TraitExpr::Ops(ops))) => self
                .eval_ops(tile, &ops)
                .unwrap_or(Value::Num(0.0)),
            (None, None) => self.default_value(tile, name),
        };
        self.visiting.remove(&key);
        self.cache.insert(key, value.clone());
        value
    }

    fn default_value(&mut self, tile: usize, name: &str) -> Value {
        match name {
            "alpha" | "brightness" => Value::Num(255.0),
            "visible" => Value::Num(1.0),
            // 未設定トレイトは 0 と読む (text_box の button_text が
            // 「親 font == 0」を条件に +2 する式が根拠)。フォント 0 は
            // 描画側で既定フォントへ解決する (FontSet::get)。
            "font" => Value::Num(0.0),
            "string" => Value::Text(String::new()),
            "width" if tile == self.tree.root => Value::Num(self.env.screen.width),
            "height" if tile == self.tree.root => Value::Num(self.env.screen.height),
            "width" if self.tree.tiles[tile].kind == TileKind::Text => {
                Value::Num(self.text_intrinsic(tile).0)
            }
            "height" if self.tree.tiles[tile].kind == TileKind::Text => {
                Value::Num(self.text_intrinsic(tile).1)
            }
            _ => Value::Num(0.0),
        }
    }

    /// テキストタイルの固有寸法 (幅, 高さ) をフォント実測で得る。
    fn text_intrinsic(&mut self, tile: usize) -> (f32, f32) {
        let text = self.trait_string(tile, "string");
        let font_id = self.trait_num(tile, "font") as u32;
        let wrap = self.trait_num(tile, "wrapwidth");
        match self.env.fonts.get(font_id) {
            Some(font) => {
                let layout = font.layout(&text, wrap);
                (layout.width, layout.height)
            }
            None => (0.0, 0.0),
        }
    }

    /// 演算子列を評価する。末尾の onlyif で棄却された場合は None
    /// (入れ子式が外側の演算子ごと無効になる意味論)。
    fn eval_ops(&mut self, tile: usize, ops: &[Op]) -> Option<Value> {
        self.eval_ops_seeded(tile, ops, Value::Num(0.0))
    }

    /// 蓄積値の種を指定して演算子列を評価する (コード供給値と
    /// XML 式の合成規則。eval_trait のコメント参照)。
    fn eval_ops_seeded(&mut self, tile: usize, ops: &[Op], seed: Value) -> Option<Value> {
        let mut acc = seed;
        let mut pending: Option<Value> = None;
        let mut discarded_tail = false;
        for op in ops {
            if op.name == "onlyif" || op.name == "onlyifnot" {
                let cond = self.eval_condition(tile, op);
                let take = if op.name == "onlyif" { cond } else { !cond };
                if take {
                    if let Some(p) = pending.take() {
                        acc = p;
                    }
                    discarded_tail = false;
                } else {
                    pending = None;
                    discarded_tail = true;
                }
                continue;
            }
            discarded_tail = false;
            if let Some(p) = pending.take() {
                acc = p;
            }
            pending = self.apply_op(tile, op, &acc);
        }
        if let Some(p) = pending {
            acc = p;
            discarded_tail = false;
        }
        if discarded_tail {
            None
        } else {
            Some(acc)
        }
    }

    fn eval_condition(&mut self, tile: usize, op: &Op) -> bool {
        if let Some(src) = &op.src {
            return self
                .fetch(tile, src, op.trait_name.as_deref(), &Value::Num(0.0))
                .truthy();
        }
        match &op.body {
            Some(OpBody::Literal(v)) => trait_const_value(v).truthy(),
            Some(OpBody::Expr(inner)) => self
                .eval_ops(tile, inner)
                .map(|v| v.truthy())
                .unwrap_or(false),
            None => false,
        }
    }

    fn apply_op(&mut self, tile: usize, op: &Op, acc: &Value) -> Option<Value> {
        let operand: Option<Value> = if let Some(src) = &op.src {
            Some(self.fetch(tile, src, op.trait_name.as_deref(), acc))
        } else {
            match &op.body {
                Some(OpBody::Literal(v)) => Some(trait_const_value(v)),
                Some(OpBody::Expr(inner)) => self.eval_ops(tile, inner),
                None => None,
            }
        };
        let a = acc.as_num();
        match op.name.as_str() {
            "copy" => operand,
            "add" => {
                let o = operand?;
                match (&acc, &o) {
                    (Value::Text(x), Value::Text(y)) => {
                        Some(Value::Text(format!("{x}{y}")))
                    }
                    _ => Some(Value::Num(a + o.as_num())),
                }
            }
            "sub" => operand.map(|o| Value::Num(a - o.as_num())),
            "mul" | "mult" => operand.map(|o| Value::Num(a * o.as_num())),
            "div" => operand.map(|o| {
                let d = o.as_num();
                Value::Num(if d != 0.0 { a / d } else { 0.0 })
            }),
            "min" => operand.map(|o| Value::Num(a.min(o.as_num()))),
            "max" => operand.map(|o| Value::Num(a.max(o.as_num()))),
            "and" => {
                let o = operand.unwrap_or_else(|| acc.clone());
                Some(Value::Num(bool_num(acc.truthy() && o.truthy())))
            }
            "or" => {
                let o = operand.unwrap_or_else(|| acc.clone());
                Some(Value::Num(bool_num(acc.truthy() || o.truthy())))
            }
            "not" => match operand {
                Some(o) => Some(Value::Num(bool_num(!o.truthy()))),
                None => Some(Value::Num(bool_num(!acc.truthy()))),
            },
            "eq" => operand.map(|o| Value::Num(bool_num(values_equal(acc, &o)))),
            "gt" => operand.map(|o| Value::Num(bool_num(a > o.as_num()))),
            "lt" => operand.map(|o| Value::Num(bool_num(a < o.as_num()))),
            // 以下は list_box.xml / scrollbar_vert.xml (MessageMenu と
            // HUD のプレハブ閉包) で実測した演算子。
            "gte" => operand.map(|o| Value::Num(bool_num(a >= o.as_num()))),
            "neq" => operand.map(|o| Value::Num(bool_num(!values_equal(acc, &o)))),
            // floor / ceil / abs / round は蓄積値への単項 (round は非 0 で刻み幅) 演算。
            "floor" => Some(Value::Num(a.floor())),
            "ceil" => Some(Value::Num(a.ceil())),
            "abs" => Some(Value::Num(a.abs())),
            "round" => {
                let step = operand.map(|o| o.as_num()).unwrap_or(0.0);
                if step > 0.0 {
                    Some(Value::Num((a / step).round() * step))
                } else {
                    Some(Value::Num(a.round()))
                }
            }
            "mod" => operand.map(|o| {
                let d = o.as_num();
                Value::Num(if d != 0.0 { a % d } else { 0.0 })
            }),
            _ => operand.or_else(|| Some(acc.clone())),
        }
    }

    /// src 参照を解決してトレイト値を引く。
    /// トレイト名が `_` で終わる場合は蓄積値 (整数) を連結する動的参照。
    fn fetch(&mut self, from: usize, src: &str, trait_name: Option<&str>, acc: &Value) -> Value {
        let raw_name = trait_name.unwrap_or("");
        let name = if raw_name.ends_with('_') {
            format!("{}{}", raw_name, acc.as_num() as i64)
        } else {
            raw_name.to_string()
        };
        match self.resolve_source(from, src) {
            Some(Source::Screen) => Value::Num(match name.as_str() {
                "width" => self.env.screen.width,
                "height" => self.env.screen.height,
                "cropx" => self.env.screen.cropx,
                "cropy" => self.env.screen.cropy,
                "resolutionconverter" => self.env.screen.resolutionconverter,
                _ => 0.0,
            }),
            Some(Source::Globals) => self.eval_globals_trait(&name),
            Some(Source::Io) => self
                .env
                .io
                .get(&name)
                .cloned()
                .unwrap_or(Value::Num(0.0)),
            Some(Source::Tile(t)) => self.eval_trait(t, &name),
            None => Value::Num(0.0),
        }
    }

    /// globals 木のトレイト評価。globals 側の木を対象とする
    /// サブ評価器で評価する (me() は Strings rect 自身を指す)。
    fn eval_globals_trait(&mut self, name: &str) -> Value {
        let mut sub = Evaluator::new(self.globals, self.globals, self.env);
        let root = self.globals.root;
        sub.eval_trait(root, name)
    }

    fn resolve_source(&self, from: usize, src: &str) -> Option<Source> {
        let s = src.trim();
        match s {
            "screen()" => return Some(Source::Screen),
            "globals()" => return Some(Source::Globals),
            "io()" => return Some(Source::Io),
            "me()" => return Some(Source::Tile(from)),
            "parent()" => {
                return self.tree.tiles[from].parent.map(Source::Tile);
            }
            _ => {}
        }
        if let Some(inner) = s.strip_prefix("sibling(").and_then(|x| x.strip_suffix(')')) {
            let parent = self.tree.tiles[from].parent?;
            return self.tree.child_named(parent, inner.trim()).map(Source::Tile);
        }
        if let Some(inner) = s.strip_prefix("child(").and_then(|x| x.strip_suffix(')')) {
            return self.tree.child_named(from, inner.trim()).map(Source::Tile);
        }
        // 裸のタイル名: 兄弟 → 木全体の順で探す (safe_zone.xml の用例)。
        if let Some(parent) = self.tree.tiles[from].parent {
            if let Some(t) = self.tree.child_named(parent, s) {
                return Some(Source::Tile(t));
            }
        }
        self.tree.find_by_name(s).map(Source::Tile)
    }

    // -----------------------------------------------------------------
    // レイアウト

    /// 全タイルの矩形を計算する (インデックスはツリーと対応)。
    pub fn layout_all(&mut self) -> Vec<TileBox> {
        let mut out = vec![
            TileBox {
                anchor: [0.0, 0.0],
                rect: [0.0, 0.0, 0.0, 0.0]
            };
            self.tree.tiles.len()
        ];
        let root = self.tree.root;
        self.layout_tile(root, [0.0, 0.0], &mut out);
        out
    }

    fn layout_tile(&mut self, tile: usize, origin: [f32; 2], out: &mut Vec<TileBox>) {
        let w = self.trait_num(tile, "width");
        let h = self.trait_num(tile, "height");
        let x = self.trait_num(tile, "x");
        let y = self.trait_num(tile, "y");
        let justify = self.trait_num(tile, "justify") as i32;
        // justify アンカー (x から幅を差し引く配置) はテキストタイルの
        // 規則。非テキストタイルでは x が矩形左端そのものであり、
        // text_box プレハブは x 式の中で自前にシフトする
        // (プレハブ冒頭の "Tile is x-shifted for justification" が根拠。
        // 二重に差し引くと OK ボタンが幅の分だけ左へずれる)。
        let joff = if self.tree.tiles[tile].kind == TileKind::Text {
            match justify {
                1 => w / 2.0,
                2 => w,
                _ => 0.0,
            }
        } else {
            0.0
        };
        let box_x = origin[0] + x - joff;
        let box_y = origin[1] + y;
        out[tile] = TileBox {
            anchor: [origin[0] + x, origin[1] + y],
            rect: [box_x, box_y, w, h],
        };
        let locus = self.trait_num(tile, "locus") != 0.0;
        let child_origin = if locus { [box_x, box_y] } else { origin };
        let children = self.tree.tiles[tile].children.clone();
        for child in children {
            self.layout_tile(child, child_origin, out);
        }
    }
}

/// タイルの矩形 (アンカー点と [左, 上, 幅, 高さ])。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TileBox {
    pub anchor: [f32; 2],
    pub rect: [f32; 4],
}

fn bool_num(b: bool) -> f32 {
    if b {
        1.0
    } else {
        0.0
    }
}

fn values_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Text(x), Value::Text(y)) => x == y,
        (Value::Entity(x), Value::Entity(y)) => x == y,
        _ => (a.as_num() - b.as_num()).abs() < f32::EPSILON,
    }
}

/// 文字列中の `&-sX;` 参照 (および出荷 XML の `;` 欠落形 `&-sX`) を解決表で置換する。
/// 未知の参照はそのまま残す。
pub fn resolve_string_refs(s: &str, strings: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find("&-s") {
        let after = &rest[start + 2..];
        let id_len = after
            .bytes()
            .take_while(|b| b.is_ascii_alphanumeric() || *b == b'_')
            .count();
        if id_len <= 1 {
            out.push_str(&rest[..start + 3]);
            rest = &rest[start + 3..];
            continue;
        }
        let key = &after[..id_len];
        let has_semi = after.as_bytes().get(id_len) == Some(&b';');
        let end = start + 2 + id_len + usize::from(has_semi);
        out.push_str(&rest[..start]);
        match strings.get(key) {
            Some(v) => out.push_str(v),
            None => out.push_str(&rest[start..end]),
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}
