//! d04: 0x0047df80, 0x004704a0, 0x0046fbd0 の下書き。
//! 未同定の呼び出し先・全域値は named seam（トレイト／引数）として差し込む。
use std::collections::VecDeque;

// ---------- 0x0047df80: オブジェクト初期化 ----------

/// 初期化対象オブジェクト。
#[derive(Clone, Debug, Default)]
pub struct InitObj {
    /// 参照トークン。
    pub ref_token: Option<usize>,
    /// 生成されたペアのトークン。
    pub pair: Option<usize>,
    /// フィールド 0x08。
    pub f08: f32,
    /// フィールド 0x0C。
    pub f0c: f32,
    /// フラグ 0x10。
    pub b10: bool,
}

/// 初期化が触る全域。
#[derive(Clone, Debug, Default)]
pub struct InitGlobals {
    /// 遅延生成シングルトン。
    pub singleton: Option<usize>,
}

/// 0x0047df80 が使う外部呼び出しの seam 群。
pub trait InitSeams {
    /// ペアを生成する。
    fn alloc_pair(&mut self) -> usize;
    /// シングルトンを生成する。
    fn create_singleton(&mut self) -> usize;
    /// シングルトンを初期化する。
    fn singleton_init(&mut self, s: usize);
    /// 参照の仮想チェック。
    fn ref_check(&mut self, r: usize) -> bool;
    /// 参照への値設定（仮想関数）。
    fn ref_set(&mut self, r: usize, v: f32);
}

/// 0x0047df80: タグ 0x36 のスコープ内で参照とペアを設定し、
/// シングルトンが無ければ生成・初期化し、両フィールドを -1 にする。
pub fn init_obj(
    obj: &mut InitObj,
    globals: &mut InitGlobals,
    r: Option<usize>,
    tls_tag: &mut i32,
    seams: &mut dyn InitSeams,
) {
    let saved = *tls_tag;
    *tls_tag = 0x36;
    obj.ref_token = r;
    obj.pair = Some(seams.alloc_pair());
    if globals.singleton.is_none() {
        let s = seams.create_singleton();
        globals.singleton = Some(s);
        seams.singleton_init(s);
    }
    obj.f08 = -1.0;
    obj.f0c = -1.0;
    if let Some(r) = r {
        if seams.ref_check(r) {
            seams.ref_set(r, -1.0);
        }
    }
    obj.b10 = false;
    *tls_tag = saved;
}

// ---------- 0x004704a0: 木の走査と訪問 ----------

/// 参照情報。
#[derive(Clone, Copy, Debug)]
pub struct RefInfo {
    /// 参照トークン。
    pub id: usize,
    /// 種別値。
    pub kind_type: u32,
    /// チェック seam の結果。
    pub check_result: bool,
}

/// ノード部分。
#[derive(Clone, Debug)]
pub struct TravNode {
    /// テスト seam の結果。
    pub test_result: bool,
    /// 参照情報。
    pub ref_info: Option<RefInfo>,
    /// 子オブジェクト列。
    pub children: Vec<TravObject>,
}

/// 付帯情報（ジオメトリ側）。
#[derive(Clone, Copy, Debug)]
pub struct ExtraInfo2 {
    /// 付帯トークン。
    pub id: usize,
    /// インデックス（-1 は無効）。
    pub index: i32,
}

/// ジオメトリ部分。
#[derive(Clone, Copy, Debug)]
pub struct TravGeom {
    /// 付帯情報（種別 3 の取得結果）。
    pub extra: Option<ExtraInfo2>,
}

/// 走査対象オブジェクト。
#[derive(Clone, Debug)]
pub struct TravObject {
    /// フラグ（ビット0が立つと対象外）。
    pub flags: u32,
    /// ノードとしての側面。
    pub node: Option<TravNode>,
    /// ジオメトリとしての側面。
    pub geometry: Option<TravGeom>,
}

/// 走査の所有者と全域。
#[derive(Clone, Debug, Default)]
pub struct TravOwner {
    /// 所有者の値（ペアの既定値）。
    pub value: Option<usize>,
    /// 現在参照（全域、走査中に設定・消去される）。
    pub global_current: Option<usize>,
    /// 引きマップ全域の有無。
    pub has_lookup: bool,
}

/// 0x004704a0 が使う外部呼び出しの seam 群。
pub trait TravSeams {
    /// 引きマップに参照が含まれるか（削除系 seam の出力）。
    fn lookup_contains(&mut self, r: Option<usize>) -> bool;
    /// 付帯情報への訪問（訪問関数トークンは固定）。
    fn visit(&mut self, extra: usize, pair_value: Option<usize>);
}

/// 0x004704a0: ノードなら子を再帰し、ジオメトリなら付帯情報を訪問する。
/// ノードの参照が引きマップにヒットした場合、種別が 0x2A..=0x2D で強制でない場合、
/// および参照チェックが真の場合はそのノードで打ち切る。
pub fn traverse(
    owner: &mut TravOwner,
    object: &TravObject,
    force: bool,
    seams: &mut dyn TravSeams,
) {
    if object.flags & 1 != 0 {
        return;
    }
    if let Some(node) = &object.node {
        let mut restore = false;
        if node.test_result {
            let ref_id = node.ref_info.map(|r| r.id);
            let mut hit = false;
            if owner.has_lookup {
                hit = seams.lookup_contains(ref_id);
            }
            if let Some(r) = &node.ref_info {
                if hit {
                    return;
                }
                if (0x2a..=0x2d).contains(&r.kind_type) && !force {
                    return;
                }
                if r.check_result {
                    return;
                }
                restore = true;
                owner.global_current = Some(r.id);
            } else if hit {
                return;
            }
        }
        let count = node.children.len();
        for i in 0..count {
            traverse(owner, &node.children[i], force, seams);
        }
        if restore {
            owner.global_current = None;
        }
        return;
    }
    if let Some(geom) = &object.geometry {
        if let Some(extra) = &geom.extra {
            if extra.index != -1 {
                let pair_value = owner.global_current.or(owner.value);
                seams.visit(extra.id, pair_value);
            }
        }
    }
}

// ---------- 0x0046fbd0: セル予算の集計 ----------

/// 集計出力。
#[derive(Clone, Copy, Debug, Default)]
pub struct BudgetOut {
    /// テクスチャ側合計。
    pub t: f32,
    /// モデル側合計。
    pub m: f32,
}

/// 0x0046fbd0 が使う外部呼び出しの seam 群。
pub trait BudgetSeams {
    /// 前処理。
    fn prep(&mut self);
    /// 内部セルの取得。
    fn get_interior_cell(&mut self) -> Option<usize>;
    /// セルのワールドスペース取得。
    fn worldspace_of(&mut self, cell: usize) -> usize;
    /// 全域グリッド寸法値。
    fn get_grid_size(&mut self) -> u32;
    /// グリッドセルの取得。
    fn get_grid_cell(&mut self, ix: u32, iy: u32) -> Option<usize>;
    /// シーン情報を生成する。
    fn new_info(&mut self) -> usize;
    /// シーン情報へセルを設定する。
    fn info_set_cell(&mut self, info: usize, cell: usize);
    /// シーン情報の収集 A。
    fn info_collect_a(&mut self, info: usize, ws: usize, include_addon: bool, flag: bool);
    /// シーン情報の収集 B。
    fn info_collect_b(&mut self, info: usize, cell: usize);
    /// テクスチャ使用マップへの収集。
    fn texmap_collect(&mut self, ws: usize, cell: usize, arg: i32);
    /// シーン情報の値（インデックス指定）。
    fn info_value_at(&mut self, info: usize, index: i32) -> f32;
    /// シーン情報のスケール済みスロット値。
    fn info_scaled_slot(&mut self, info: usize, slot: i32) -> f32;
    /// シーン情報の削除。
    fn info_delete(&mut self, info: usize, flag: i32);
    /// テクスチャ使用マップの合計。
    fn texmap_total(&mut self) -> f32;
    /// 全域マップの消去。
    fn global_map_clear(&mut self);
}

/// 0x0046fbd0: 内部セルまたは周囲グリッドのシーン情報を集め、
/// モデル側合計と（無効でないスロットの）テクスチャ側合計を出す。
/// 収集 seam の呼び出し順は内部経路（A→B→マップ）と外部経路（A→マップ→B）で
/// 原典どおり異なる。
pub fn collect_budget(
    out: &mut BudgetOut,
    collect_textures: bool,
    include_addon: bool,
    slot_disabled: &[bool; 16],
    seams: &mut dyn BudgetSeams,
) {
    out.t = 0.0;
    out.m = 0.0;
    seams.prep();
    let mut infos: VecDeque<usize> = VecDeque::new();
    if seams.get_interior_cell().is_some() {
        let cell = seams.get_interior_cell().unwrap();
        let info = seams.new_info();
        seams.info_set_cell(info, cell);
        let ws_a = seams.worldspace_of(cell);
        seams.info_collect_a(info, ws_a, include_addon, false);
        seams.info_collect_b(info, cell);
        let ws_t = seams.worldspace_of(cell);
        seams.texmap_collect(ws_t, cell, 0);
        infos.push_back(info);
    } else {
        let icenter = seams.get_grid_size() >> 1;
        let imin = icenter - icenter.min(2);
        let imax = icenter + icenter.min(2);
        for ix in imin..=imax {
            for iy in imin..=imax {
                if let Some(cell) = seams.get_grid_cell(ix, iy) {
                    let info = seams.new_info();
                    seams.info_set_cell(info, cell);
                    let ws_a = seams.worldspace_of(cell);
                    seams.info_collect_a(info, ws_a, include_addon, false);
                    let ws_t = seams.worldspace_of(cell);
                    seams.texmap_collect(ws_t, cell, 0);
                    seams.info_collect_b(info, cell);
                    infos.push_back(info);
                }
            }
        }
    }
    while let Some(info) = infos.front().copied() {
        infos.pop_front();
        out.m += seams.info_value_at(info, 9);
        for i in 0..16i32 {
            if !slot_disabled[i as usize] {
                out.t += seams.info_scaled_slot(info, i);
            }
        }
        seams.info_delete(info, 1);
    }
    if collect_textures {
        out.m += seams.texmap_total();
    }
    seams.global_map_clear();
}
