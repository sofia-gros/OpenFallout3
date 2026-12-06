//! b01b: フォーム適用・配置・全項目処理・キーノード・登録フォーム系（5行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b01b.rs

use crate::reatk_b1_420000b::b01::{heap_context_enter, ptr_assign, RefCounted};
use crate::reatk_b1_420000b::chain::Chain;

#[cfg(test)]
#[path = "b01b_tests.rs"]
mod tests;

// ================= 0x0043bb60 =================

/// フォーム側シーム（対象検索・ビット判定・適用スロット）。
pub trait FormSeam {
    /// 対象を添字で引くシーム。
    fn find_target(&mut self, index: i32) -> u32;
    /// フラグビット判定。
    fn test_bit(&self, bit: u32) -> bool;
    /// 適用スロット 0x28 側シーム。
    fn apply_slot28(&mut self, target: u32) -> bool;
    /// 適用スロット 0x34 側シーム。
    fn apply_slot34(&mut self, target: u32) -> bool;
}

/// 対象側シーム（状態問い合わせ）。
pub trait TargetSeam {
    /// 対象の状態問い合わせシーム。
    fn check(&mut self) -> bool;
}

/// フォームを対象へ適用できるか判定する（0x0043bb60）。
///
/// トレース: 対象が null なら false。フォームから添字 -1 で対象を引く。
/// 「引いた対象が自分の対象と違う」または「対象の状態問い合わせが真」
/// のとき（短絡評価: 前者が真なら問い合わせは呼ばれない）、ビット 1 が
/// 無ければ false。ビット 0 があれば適用スロット 0x34 の結果を返し、
/// ビット 5 があれば false、どちらも無ければ適用スロット 0x28 の結果。
pub fn form_can_apply(
    target: u32,
    form: &mut impl FormSeam,
    target_seam: &mut impl TargetSeam,
) -> bool {
    if target == 0 {
        return false;
    }
    let found = form.find_target(-1);
    if found != target || target_seam.check() {
        if !form.test_bit(1) {
            return false;
        }
    }
    if form.test_bit(0) {
        return form.apply_slot34(target);
    }
    if form.test_bit(5) {
        return false;
    }
    form.apply_slot28(target)
}

// ================= 0x0043bf10 =================

/// ワールド側シーム（セル検索・プレイヤーセル取得・追加データ取得）。
pub trait PlaceWorld {
    /// 座標からセルを引くシーム。
    fn cell_at(&mut self, x: i32, y: i32) -> u32;
    /// プレイヤーのセル取得シーム（戻り値は原典でも破棄される）。
    fn player_cell(&mut self);
    /// ワールドの追加データ取得シーム。
    fn world_extra(&mut self) -> u32;
}

/// 配置まわりのシーム（行列構築・参照生成・参照への書き込み）。
pub trait PlaceSeams {
    /// 角度 (z, y, x) の順で回転行列を作るシーム。
    fn build_matrix(&mut self, z: f32, y: f32, x: f32) -> [f32; 9];
    /// 参照を生成するシーム。
    fn create_ref(
        &mut self,
        form: u32,
        a: i32,
        b: i32,
        cell: u32,
        pos: [f32; 3],
        matrix: [f32; 9],
    ) -> u32;
    /// 生成した参照へフラグを書くシーム。
    fn ref_set_flag(&mut self, r: u32, flag: bool);
    /// 生成した参照へ追加データを付けるシーム。
    fn ref_extra_add(&mut self, r: u32, extra: u32);
}

/// フォーム種別 0x51 の参照を配置する（0x0043bf10）。
///
/// トレース: フォームが null、または種別が 0x51 でなければ null を返す。
/// ワールドがある場合、位置 x/y を int 化（変換はシーム）して 12 ビット
/// 右シフトした座標でセルを引き、引けなければプレイヤーセル取得シームを
/// 呼ぶ（戻り値は使わない）。ワールドが無ければ引数のセルを使う。
/// 角度 (z, y, x) で行列を作り、(フォーム, 0, 0, セル, 位置, 行列) で
/// 参照を生成する。セルが引けずワールドがある場合のみ、生成した参照へ
/// フラグ true を書き、ワールドの追加データを付ける。
pub fn place_reference<W: PlaceWorld, S: PlaceSeams>(
    form: u32,
    form_type: u8,
    position: [f32; 3],
    angles: [f32; 3],
    cell: u32,
    world: Option<&mut W>,
    float_to_int: impl Fn(f32) -> i32,
    seams: &mut S,
) -> u32 {
    let mut result = 0u32;
    if form != 0 && form_type == 0x51 {
        let mut world = world;
        let has_world = world.is_some();
        let destination;
        if let Some(w) = world.as_deref_mut() {
            let x = float_to_int(position[0]);
            let y = float_to_int(position[1]);
            let found = w.cell_at(x >> 12, y >> 12);
            if found == 0 {
                w.player_cell();
            }
            destination = found;
        } else {
            destination = cell;
        }
        let matrix = seams.build_matrix(angles[2], angles[1], angles[0]);
        result = seams.create_ref(form, 0, 0, destination, position, matrix);
        if destination == 0 && has_world {
            seams.ref_set_flag(result, true);
            let extra = world.as_deref_mut().unwrap().world_extra();
            seams.ref_extra_add(result, extra);
        }
    }
    result
}

// ================= 0x0042b6e0 =================

/// 全項目を処理し全て真なら真を返す（0x0042b6e0）。
///
/// トレース: ヒープ文脈 9 のガード下。結果はまず count != 0 で初期化し、
/// 真の場合のみチェーン全ノードを辿る。item が null でないノードごとに
/// 処理シームを呼び、結果へ &= する（ビット積代入なので結果が偽に
/// なっても残りの項目は全て呼ばれる）。
pub fn process_all_items(
    chain: &Chain,
    count: i32,
    heap_ctx: &mut i32,
    process: &mut impl FnMut(u32) -> bool,
) -> bool {
    let saved = heap_context_enter(heap_ctx, 9);
    let mut result = count != 0;
    if result {
        for &item in &chain.items {
            if item != 0 {
                result &= process(item);
            }
        }
    }
    *heap_ctx = saved;
    result
}

// ================= 0x00437c70 =================

/// キーと 3 つの値を持つチェーンノード。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeyNode {
    /// キー対象 id。
    pub key: u32,
    /// 値 3 つ（スマートポインタ列）。
    pub values: [u32; 3],
    /// 次ノード id。
    pub next: u32,
}

/// キーが無ければノードを作って先頭へ足す（0x00437c70）。
///
/// トレース: キーが null なら何もしない。チェーンを辿り同じキーを持つ
/// ノードがあれば何もしない。無ければノードを新規作成し、キー代入
/// （参照カウント代入シーム）、先頭へ連結、値 3 つを確保して
/// 値[0] へキーを代入し、値[1]・値[2] へはキーから派生させるシームの
/// 結果を Set 代入する（派生は各反復でその都度呼ぶ）。
pub fn add_key_node(
    nodes: &mut Vec<KeyNode>,
    head: &mut u32,
    objs: &mut Vec<RefCounted>,
    key: u32,
    derive: &mut impl FnMut(u32) -> u32,
) {
    if key == 0 {
        return;
    }
    let mut node = *head;
    while node != 0 {
        let entry = nodes[(node - 1) as usize];
        if entry.key == key {
            return;
        }
        node = entry.next;
    }
    nodes.push(KeyNode::default());
    let new_id = nodes.len() as u32;
    let mut key_slot = 0u32;
    ptr_assign(objs, &mut key_slot, key);
    nodes[(new_id - 1) as usize].key = key_slot;
    let first = *head;
    nodes[(new_id - 1) as usize].next = first;
    *head = new_id;
    let mut values = [0u32; 3];
    ptr_assign(objs, &mut values[0], key);
    for i in 1..3 {
        let derived = derive(key);
        ptr_assign(objs, &mut values[i], derived);
    }
    nodes[(new_id - 1) as usize].values = values;
}

// ================= 0x00430ff0 =================

/// vtable の同定用タグ（実ポインタ値は未同定のため named seam）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VtableTag {
    /// 登録フォーム側の vtable。
    RegisteredForm,
    /// レジストリ側の vtable。
    Registry,
}

/// フォームレジストリの状態（シングルトンのシーム）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormRegistryState {
    /// 生成されたかどうか。
    pub created: bool,
    /// 登録されたフォーム id の列（登録順）。
    pub registered: Vec<u32>,
}

/// 登録フォーム（基底コンストラクタで id と値を保持）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegisteredForm {
    /// フォーム id。
    pub id: i32,
    /// 値。
    pub value: f32,
    /// vtable タグ。
    pub vtable: VtableTag,
}

/// 登録フォームを構築する（0x00430ff0）。
///
/// トレース: 基底側で id、value の順に代入し、vtable を差し替えてから、
/// レジストリシングルトン（無ければ生成するシーム）へ自分を登録する
/// （登録は `registered` への記録シーム）。
pub fn construct_registered_form(
    registry: &mut Option<FormRegistryState>,
    self_id: u32,
    id: i32,
    value: f32,
) -> RegisteredForm {
    let form = RegisteredForm {
        id,
        value,
        vtable: VtableTag::RegisteredForm,
    };
    if registry.is_none() {
        *registry = Some(FormRegistryState {
            created: true,
            registered: Vec::new(),
        });
    }
    registry.as_mut().unwrap().registered.push(self_id);
    form
}
