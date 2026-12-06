//! b03: 読み込み・適用・一掃・モデル生成系の下書き群（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b03.rs

use crate::reatk_b1_420000b::b01::RefCounted;
use crate::reatk_b1_420000b::chain::Chain;

#[cfg(test)]
#[path = "b03_tests.rs"]
mod tests;

// ================= 0x0042e210 =================

/// 基底情報（接頭辞とパス文字列）。
#[derive(Clone, Debug, PartialEq)]
pub struct BaseInfo {
    /// 接頭辞取得シームの結果。
    pub prefix: String,
    /// パス文字列（None は data が null）。
    pub path: Option<String>,
}

impl BaseInfo {
    /// パスがあるか（data が非 null かつ先頭バイトが 0 でない）。
    fn has_path(&self) -> bool {
        matches!(&self.path, Some(p) if !p.is_empty())
    }
    fn path_str(&self) -> &str {
        self.path.as_deref().unwrap_or("")
    }
}

/// 参照情報（基底・フラグ・保持者）。
#[derive(Clone, Debug, PartialEq)]
pub struct RefModelInfo {
    /// 基底（null の場合は原典では未定義動作のため対象外）。
    pub base: Option<BaseInfo>,
    /// フラグ 64 ビット（レベルはビット 16 から 1 バイト）。
    pub flags: i64,
    /// 保持者 id（0 が null）。
    pub holder: u32,
}

/// 参照モデル読み込みのシーム群。
pub trait LoadRefSeams {
    /// パス修整シーム。
    fn fix_path(&mut self, full: &str) -> String;
    /// 管理側の読み込みシーム。
    fn mgr_load(&mut self, path: &str, level: u8, r: u32);
    /// 保持者パートでの読み込みシーム（仮想 Load）。
    fn load_part(&mut self, part: u32);
}

/// 参照のモデルを読み込む（0x0042e210）。
///
/// トレース: 基底にパスがあれば、接頭辞＋パスを連結（260 バイト
/// バッファはモデルでは文字列連結で表す）し、修整シームを通して
/// 管理シームへ (修整済みパス, フラグのビット 16 バイト, 自分) で渡す。
/// 続いて保持者があればそのパート、無ければ null パートで読み込み
/// シームを呼ぶ。基底が null の入力は原典では未定義動作のため対象外
/// とし、この下書きではパス処理を飛ばす。
pub fn load_ref_model(info: &RefModelInfo, self_id: u32, seams: &mut impl LoadRefSeams) {
    if let Some(base) = &info.base {
        if base.has_path() {
            let full = format!("{}{}", base.prefix, base.path_str());
            let fixed = seams.fix_path(&full);
            let level = ((info.flags >> 16) as u8) as u8;
            seams.mgr_load(&fixed, level, self_id);
        }
    }
    let part = if info.holder != 0 { info.holder } else { 0 };
    seams.load_part(part);
}

// ================= 0x00433ea0 =================

/// 全セルへ引数を適用する（0x00433ea0）。
///
/// トレース: 自分のセルがあればそれへ適用シームを呼んで戻る。無ければ
/// 格子サイズの二重ループ（x が外側、y が内側）でセル引きシームの
/// 結果へ適用する。本体のループ条件にある this チェックはメンバ呼び
/// 出しでは常に真なので、モデルでは落としている。
pub fn apply_to_cells(
    cell: u32,
    grid_size: u32,
    arg: i32,
    lookup: &mut impl FnMut(u32, u32) -> u32,
    apply: &mut impl FnMut(u32, i32),
) {
    if cell != 0 {
        apply(cell, arg);
        return;
    }
    for x in 0..grid_size {
        for y in 0..grid_size {
            let found = lookup(x, y);
            apply(found, arg);
        }
    }
}

// ================= 0x00434080 =================

/// 所有オブジェクトを差し替える（0x00434080）。
///
/// トレース: 旧オブジェクトがあれば（新オブジェクトと同一でも）
/// 破棄シームで delete し、スロットへ新しいオブジェクトを代入する。
pub fn set_owned(slot: &mut u32, obj: u32, delete: &mut impl FnMut(u32)) {
    if *slot != 0 {
        delete(*slot);
    }
    *slot = obj;
}

// ================= 0x00437b20 =================

/// 保持参照を手放す（0x00437b20）。
///
/// トレース: 参照があれば現在の値を読み、原子的に減算するシーム
/// （RefCounted の減算で表す）を行い、0 になったら破棄シーム
/// （delete_this_calls で記録）し、スロットを 0 にする。
pub fn drop_held_ref(slot: &mut u32, objs: &mut [RefCounted]) {
    if *slot != 0 {
        let current = *slot;
        let obj = &mut objs[(current - 1) as usize];
        obj.ref_count -= 1;
        if obj.ref_count == 0 {
            obj.delete_this_calls += 1;
        }
        *slot = 0;
    }
}

// ================= 0x00435780 =================

/// 項目適用のシーム群。
pub trait ApplySeams {
    /// 項目の初期化シーム（大域アドレス 2 つと 0 を渡す呼び出し）。
    fn item_setup(&mut self, item: u32);
    /// 対象への適用シーム。
    fn apply_to(&mut self, target: u32, item: u32, b: i32, c: i32, d: f32, e: bool) -> bool;
    /// 格子セル引きシーム（セルの対象 id、0 が null）。
    fn grid_cell(&mut self, x: u32, y: u32) -> u32;
}

/// 項目を対象へ適用する（0x00435780）。
///
/// トレース: 項目が null、または真理値引数 e が偽なら何もせず偽。
/// 項目の参照があれば減算し、0 で通知シーム（delete_this_calls で
/// 記録）して項目の参照を 0 にする。項目初期化シームを呼び、管理側の
/// 対象があればそれへ適用した結果を返す。無ければ格子を全走査し
/// （x 外側・y 内側、セルが非 null で適用が真なら結果を真にする）、
/// 走査結果を返す。
pub fn apply_item(
    item: u32,
    item_ref: &mut u32,
    b: i32,
    c: i32,
    d: f32,
    e: bool,
    grid_size: u32,
    manager_target: u32,
    objs: &mut [RefCounted],
    seams: &mut impl ApplySeams,
) -> bool {
    let mut res = false;
    if item != 0 && e {
        if *item_ref != 0 {
            let r = *item_ref;
            let obj = &mut objs[(r - 1) as usize];
            obj.ref_count -= 1;
            if obj.ref_count == 0 {
                obj.delete_this_calls += 1;
            }
            *item_ref = 0;
        }
        seams.item_setup(item);
        if manager_target != 0 {
            res = seams.apply_to(manager_target, item, b, c, d, e);
        } else {
            let mut result = false;
            for x in 0..grid_size {
                for y in 0..grid_size {
                    let cell = seams.grid_cell(x, y);
                    if cell != 0 && seams.apply_to(cell, item, b, c, d, e) {
                        result = true;
                    }
                }
            }
            res = result;
        }
    }
    res
}

// ================= 0x0042e150 =================

/// 項目リスト（個数バイトと項目列）。
#[derive(Clone, Debug, PartialEq)]
pub struct ItemList {
    /// 個数（unsigned char）。
    pub count: u8,
    /// 項目 id の列。
    pub items: Vec<u32>,
}

/// エントリ（対象 id を保持、0 が null）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EntryTarget {
    /// 対象 id。
    pub target: u32,
}

/// 項目・エントリ読み込みのシーム群。
pub trait LoadItemsSeams {
    /// 管理側の項目読み込みシーム。
    fn mgr_load_item(&mut self, item: u32, level: u8, r: u32);
    /// 対象呼び出しシーム。
    fn target_call(&mut self, target: u32, level: u8, r: u32, flag: i32);
    /// 仮想スロット 0x28 シーム。
    fn v28(&mut self);
}

/// 項目リストと保持者エントリを読み込む（0x0042e150）。
///
/// トレース: レベルはフラグのビット 16 バイト。リストがあれば個数
/// ぶん項目を辿り、非 null の項目を管理シームへ (項目, レベル, 自分)
/// で渡す。保持者データ（呼び出し側で取得済みのチェーン）があれば
/// 全ノードを辿り、エントリとその対象が非 null のものだけ対象
/// シームへ (レベル, 自分, 0) で呼ぶ。最後にフラグへ 4 を立て、
/// 仮想スロット 0x28 シームを呼ぶ。
pub fn load_items_and_entries(
    list: Option<&ItemList>,
    holder_chain: Option<(&Chain, &[EntryTarget])>,
    flags: i64,
    self_id: u32,
    flags3c: &mut u8,
    seams: &mut impl LoadItemsSeams,
) {
    let level = (flags >> 16) as u8;
    if let Some(list) = list {
        let count = list.count as usize;
        if count != 0 {
            for i in 0..count {
                let item = list.items[i];
                if item != 0 {
                    seams.mgr_load_item(item, level, self_id);
                }
            }
        }
    }
    if let Some((chain, entries)) = holder_chain {
        for &node_item in &chain.items {
            if node_item != 0 {
                let entry = &entries[(node_item - 1) as usize];
                if entry.target != 0 {
                    seams.target_call(entry.target, level, self_id, 0);
                }
            }
        }
    }
    *flags3c |= 4;
    seams.v28();
}

// ================= 0x00435070 =================

/// 一掃対象セルの情報。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepCell {
    /// 状態バイト（付着判定に使う）。
    pub state26: u8,
    /// チェック callee の結果（真なら残す）。
    pub check_result: bool,
    /// ワールド取得 callee の結果 id。
    pub world_id: u32,
}

/// 付着判定の内部トレース: 状態 2,3,4 は偽、5,6 は真、それ以外は偽。
fn is_attached(cell: &SweepCell) -> bool {
    matches!(cell.state26, 5 | 6)
}

/// セル一掃のシーム群。
pub trait SweepSeams {
    /// 追い出しシーム。
    fn evict(&mut self, cell: u32);
    /// サブオブジェクト取得シーム。
    fn get_sub(&mut self, owner: u32) -> u32;
    /// サブオブジェクト呼び出しシーム。
    fn sub_call(&mut self, sub: u32);
}

/// セル列を一掃し追い出した数を返す（0x00435070）。
///
/// トレース: 容量ぶん走査し、項目が非 null で、（フラグが真かつ
/// 付着している場合は除く）チェックが偽で、（ワールド指定が無いか
/// セルのワールドが一致すれば）追い出しシームへ渡し、その位置を
/// 0 にして数を増やす。走査後、先頭項目が null で保持サブ元が
/// あれば取得シームを呼び（条件判定と実呼び出しで 2 回呼ばれる）、
/// 結果が非 null ならその呼び出しシームを実行する。
pub fn sweep_cells(
    items: &mut [u32],
    cells: &[SweepCell],
    flag: bool,
    world: u32,
    capacity: u32,
    sub_owner: u32,
    seams: &mut impl SweepSeams,
) -> i32 {
    let mut count = 0i32;
    let f = flag;
    let mut i = 0usize;
    while i < capacity as usize {
        let id = items[i];
        if id != 0 {
            let cell = &cells[(id - 1) as usize];
            if !(f && is_attached(cell)) && !cell.check_result {
                if world == 0 || cell.world_id == world {
                    seams.evict(id);
                    items[i] = 0;
                    count += 1;
                }
            }
        }
        i += 1;
    }
    if items[0] == 0 && sub_owner != 0 {
        if seams.get_sub(sub_owner) != 0 {
            let sub = seams.get_sub(sub_owner);
            seams.sub_call(sub);
        }
    }
    count
}

// ================= 0x0042d8b0 =================

/// モデル読み込みのシーム群。
pub trait ModelSeams {
    /// 検索オブジェクト取得シーム（本体では 2 回呼ばれる）。
    fn get_lookup(&mut self) -> bool;
    /// 検索シーム（ファイル名）→ (オブジェクト id, リソース id)。
    fn find(&mut self, filename: &str) -> (u32, u32);
    /// タスク生成シーム（確保＋構築）。
    fn make_task(&mut self, obj: u32, res: u32) -> u32;
    /// タスクへの親設定シーム。
    fn task_set_parent(&mut self, task: u32, parent: u32);
    /// タスク実行シーム。
    fn task_execute(&mut self, task: u32);
    /// 代替読み込みシーム。
    fn load_fallback(&mut self, path: &str, priority: i32, parent: u32, flag: i32);
    /// ローカルスマートポインタ 2 つの破棄シーム（スコープ終了時）。
    fn release_locals(&mut self);
}

/// モデルを読み込む（0x0042d8b0）。
///
/// トレース: パスは "Meshes\\" ＋ソース名。ファイル名文字列を作り
/// （モデルでは文字列そのもの）、検索取得シームを 2 回呼び、両方真で
/// 検索が成功しオブジェクトとリソースの両方があれば: 親があれば
/// タスクを生成して親設定→実行し、戻る。いずれかが欠ければ代替
/// 文字列で代替読み込みシーム (パス, priority, 親, 1) を呼ぶ。
/// どちらの経路でも最後にローカル 2 つの破棄シームが走る。
/// 未使用引数は原典でも使われない。
pub fn load_model(source_name: &str, priority: i32, parent: u32, seams: &mut impl ModelSeams) {
    let path = format!("Meshes\\{source_name}");
    let filename = path.clone();
    let mut found = (0u32, 0u32);
    if seams.get_lookup() && seams.get_lookup() {
        found = seams.find(&filename);
    }
    if found.0 != 0 && found.1 != 0 {
        if parent != 0 {
            let task = seams.make_task(found.0, found.1);
            seams.task_set_parent(task, parent);
            seams.task_execute(task);
        }
        seams.release_locals();
        return;
    }
    seams.load_fallback(&path, priority, parent, 1);
    seams.release_locals();
}
