//! b04: 格子位置・参照通知・スロット検索・時刻進行・一回限り更新・
//! キュー待ち・名前登録・セルフラグ系の下書き群（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b04.rs

use crate::reatk_b1_420000b::b01::RefCounted;
use crate::reatk_b1_420000b::b02::IterState;

#[cfg(test)]
#[path = "b04_tests.rs"]
mod tests;

// ================= 0x00439940 =================

/// 格子位置の所有者状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridOwner {
    /// セル x（+0x24）。
    pub x: i32,
    /// セル y（+0x28）。
    pub y: i32,
    /// 複写先 x（+0x2c）。
    pub x2: i32,
    /// 複写先 y（+0x30）。
    pub y2: i32,
    /// 抑止フィールド（+0x34、非 0 で抑止）。
    pub field34: i32,
    /// 初回判定フィールド（+0x88）。
    pub field88: i32,
}

/// 管理側の大域状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MgrState {
    /// 管理オブジェクトがあるか。
    pub present: bool,
    /// 抑止フラグ。
    pub flag: i32,
    /// 初回に渡す値（+0x0c）。
    pub value: u32,
}

/// 格子位置更新のシーム群。
pub trait GridSeams {
    /// 初回値設定シーム（別行 0x00435fb0 への呼び出し）。
    fn set_value(&mut self, v: u32);
    /// 内側更新シーム（位置の有無とフラグを渡す）。
    fn inner_update(&mut self, has_pos: bool, flags: u32);
    /// 仕上げシーム。
    fn finish(&mut self);
}

/// 格子位置を更新する（0x00439940）。
///
/// トレース: 管理オブジェクトが無い、所有者フィールドが非 0、管理側
/// フラグが非 0 のいずれかなら何もしない。現在位置を保存し、初回
/// フィールドが 0 なら管理側の値で設定シームを呼ぶ。位置があれば
/// x/y を int 化（変換はシーム）して 12 ビット右シフトした値を書き、
/// 無ければ保存値に戻す（実質無変化）。複写先へ現在位置を写し、
/// 内側更新シーム、仕上げシームの順に呼ぶ。
pub fn update_grid_position(
    owner: &mut GridOwner,
    mgr: &MgrState,
    position: Option<[f32; 2]>,
    flags: u32,
    float_to_int: impl Fn(f32) -> i32,
    seams: &mut impl GridSeams,
) {
    if !mgr.present || owner.field34 != 0 || mgr.flag != 0 {
        return;
    }
    let saved_x = owner.x;
    let saved_y = owner.y;
    if owner.field88 == 0 {
        seams.set_value(mgr.value);
    }
    if let Some(pos) = position {
        owner.x = float_to_int(pos[0]) >> 12;
        owner.y = float_to_int(pos[1]) >> 12;
    } else {
        owner.x = saved_x;
        owner.y = saved_y;
    }
    owner.x2 = owner.x;
    owner.y2 = owner.y;
    seams.inner_update(position.is_some(), flags);
    seams.finish();
}

// ================= 0x00430ae0 =================

/// 参照のセル対応（+0x3c のセル id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefCell {
    /// セル id（0 が null）。
    pub cell: u32,
}

/// セルに属する参照へ通知する（0x00430ae0）。
///
/// トレース: セルが null、またはセルの有効フィールドが 0 なら何も
/// しない。do-while でマップ反復シームを回し（終了は反復子フラグの
/// ビット 2）、取得できたら参照のセルが引数のセルと一致する場合のみ
/// 通知シームを呼ぶ。取得した値スマートポインタは各反復の終わりに
/// DecRef される（objs の減算で表す）。
pub fn notify_refs_for_cell(
    cell: Option<(u32, i32)>,
    refs: &[RefCell],
    objs: &mut [RefCounted],
    next: &mut impl FnMut(&mut IterState, &mut u32, &mut u32) -> bool,
    iter: &mut IterState,
    notify: &mut impl FnMut(u32),
) {
    let (cell_id, a4) = match cell {
        Some(v) => v,
        None => return,
    };
    if a4 == 0 {
        return;
    }
    loop {
        let mut key = 0u32;
        let mut value = 0u32;
        if next(iter, &mut key, &mut value) {
            if key != 0 && refs[(key - 1) as usize].cell == cell_id {
                notify(key);
            }
        }
        if value != 0 {
            let obj = &mut objs[(value - 1) as usize];
            obj.ref_count -= 1;
            if obj.ref_count == 0 {
                obj.delete_this_calls += 1;
            }
        }
        if iter.flags & 2 != 0 {
            break;
        }
    }
}

// ================= 0x00436aa0 =================

/// スロット対象（参照カウントと判定フィールド +0x18）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlotObj {
    /// 参照カウント。
    pub ref_count: i64,
    /// 判定フィールド（0 のスロットが空き）。
    pub field18: i32,
    /// DeleteThis シームの呼び出し回数。
    pub delete_this_calls: u32,
}

/// スロットポインタ代入の内部トレース（代入演算子形）。
fn slot_assign(objs: &mut [SlotObj], slot: &mut u32, new_value: u32) {
    if *slot != new_value {
        if *slot != 0 {
            let old = &mut objs[(*slot - 1) as usize];
            old.ref_count -= 1;
            if old.ref_count == 0 {
                old.delete_this_calls += 1;
            }
        }
        *slot = new_value;
        if *slot != 0 {
            objs[(*slot - 1) as usize].ref_count += 1;
        }
    }
}

/// キーとスロット列を持つチェーンノード。
#[derive(Clone, Debug, PartialEq)]
pub struct KeySlotNode {
    /// キー id。
    pub key: u32,
    /// スロット 3 つの対象 id（列自体が無い場合は None）。
    pub slots: Option<[u32; 3]>,
    /// 次ノードの添字+1（0 で終端）。
    pub next: u32,
}

/// キーでノードを探し空きスロットを返す（0x00436aa0）。
///
/// トレース: まず out へ 0 を代入する（代入演算子形で旧 out は
/// DecRef される）。チェーンを辿ってキー一致を探し、無ければ 0。
/// あれば結果 1 で、スロット列があれば 3 つを順に調べ、対象があり
/// そのフィールド +0x18 が 0 の最初のスロットを out へコピー代入
/// （コピー代入シームを slot_assign で表す）して結果 2 で戻る。
pub fn find_slot_for_key(
    nodes: &[KeySlotNode],
    head: u32,
    key: u32,
    objs: &mut [SlotObj],
    out: &mut u32,
) -> i32 {
    slot_assign(objs, out, 0);
    let mut result = 0i32;
    let mut node = head;
    let mut found: Option<usize> = None;
    while node != 0 {
        let entry = &nodes[(node - 1) as usize];
        if entry.key == key {
            found = Some((node - 1) as usize);
            break;
        }
        node = entry.next;
    }
    if let Some(idx) = found {
        result = 1;
        if let Some(slots) = nodes[idx].slots {
            for i in 0..3 {
                let p = slots[i];
                if p != 0 && objs[(p - 1) as usize].field18 == 0 {
                    slot_assign(objs, out, slots[i]);
                    result = 2;
                    break;
                }
            }
        }
    }
    result
}

