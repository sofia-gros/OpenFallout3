//! 配線済み rest スロット（モデル／生成済みの実働化）。
//!
//! 終了列のうち部品ありの 12 件を、実状態（state）・生成済みコード・
//! 判定済みモデルへ接続する。各本体は未配線スタブを呼ばず、対応する
//! 大域実体を実際に生成・破棄・除去する。
#![allow(dead_code)]

use crate::state::{with_state, GameState};

/// ハンドルの指す実オブジェクトを破棄する（中身と子実体列を空にする）。
/// seams の delete_* と同じ破棄の形（実体の解放＝保持内容の消去）。
fn destroy_object(st: &mut GameState, handle: u32) {
    if let Some(o) = st.obj_mut(handle) {
        o.bytes.clear();
        o.text.clear();
        o.children.clear();
    }
}

/// canon 0x006e2360: 生成済み fn_0 を実働 Env で実行する。
pub fn slot_006e2360() -> () {
    with_state(|st| fo3_generated::m_006e2360::g006e2360_fn_0(&mut st.env))
}

/// canon 0x0048f980: 生成済み fn_0 を実働 Env で実行する。
pub fn slot_0048f980() -> () {
    with_state(|st| fo3_generated::m_0048f980::g0048f980_fn_0(&mut st.env))
}

/// canon 0x006e4010: 生成済み fn_0 を実働 Env で実行する。
pub fn slot_006e4010() -> () {
    with_state(|st| fo3_generated::m_006e4010::g006e4010_fn_0(&mut st.env))
}

/// canon 0x005cc090: 生成済み fn_0 を実働 Env で実行する。
pub fn slot_005cc090() -> () {
    with_state(|st| fo3_generated::m_005cc090::g005cc090_fn_0(&mut st.env))
}

/// canon 0x004792a0: 大域アトム群の一括 delete（f3_decomp
/// f3staging/f3blk_00460000_o2_2.cpp の FUN_004792a0）。
/// 0x0106e7c4 から 0x0106e898 まで4バイト間隔の52セル（0x0106e7d4 と
/// 0x0106e7d8 は正典の列に含まれない）を順に delete する。
/// 配線マップ上は生成済み（gen8）だが、生成モジュールは型不一致で
/// codegen-mass の選別から落ちたため、正典トレースで直接実装する。
/// C++ の delete はセルを 0 にしないが、本体では解放の印として
/// セルを 0 化する（終了直後で後続の読み手は存在しない）。
pub fn slot_004792a0() -> () {
    with_state(|st| {
        let mut addr: u32 = 0x0106_e7c4;
        loop {
            if addr != 0x0106_e7d4 && addr != 0x0106_e7d8 {
                let p = st.env.fix::<u32>(addr);
                if p != 0 {
                    st.env.set_fix::<u32>(addr, 0);
                }
            }
            if addr == 0x0106_e898 {
                break;
            }
            addr += 4;
        }
    })
}

/// canon 0x00bfc650: 生成済み fn_0 を実働 Env で実行する。
pub fn slot_00bfc650() -> () {
    with_state(|st| fo3_generated::m_00bfc650::g00bfc650_fn_0(&mut st.env))
}

/// canon 0x00491e00: 状態の後片付け（fo3_esm::nw_b108_listb::state_cleanup_full）。
/// 正典 FUN_00491e00 のトレース: DAT_0106fcf4 があれば部品
/// （DAT_0106fd24 の component）のクリーンアップを呼び、fd24 と
/// fcfc を 0 にし、fcf4 を 0 にし、DAT_0106fd18[3] を全て 0 にする。
/// 大域オブジェクト上の相対配置（fcf4 を基点）: フラグ +0x00、
/// fcfc +0x08、fd18 配列 +0x24..+0x30、部品ポインタ fd24 +0x30。
/// モデルは有効時に ptrs[3] と arr[3] を 0 にする。正典では配列の
/// 0 化だけが無条件なので、モデル適用後に配列分を無条件で書き戻す。
pub fn slot_00491e00() -> () {
    with_state(|st| {
        let g = st.globals_obj;
        let (active, mut ptrs, mut arr, component) = match st.obj(g) {
            Some(o) => (
                o.u32_at(0x00) != 0,
                [
                    o.u32_at(0x30) as i32,
                    o.u32_at(0x08) as i32,
                    o.u32_at(0x00) as i32,
                ],
                [
                    o.u32_at(0x24) as i32,
                    o.u32_at(0x28) as i32,
                    o.u32_at(0x2c) as i32,
                ],
                o.u32_at(0x30),
            ),
            None => (false, [0; 3], [0; 3], 0),
        };
        let mut cleaned = false;
        {
            let mut cleanup = || cleaned = true;
            fo3_esm::nw_b108_listb::state_cleanup_full(
                active,
                &mut ptrs,
                &mut arr,
                &mut cleanup,
            );
        }
        if cleaned {
            // 部品クリーンアップの実体: 部品オブジェクトを破棄する。
            destroy_object(st, component);
        }
        if let Some(o) = st.obj_mut(g) {
            o.set_u32(0x30, ptrs[0] as u32);
            o.set_u32(0x08, ptrs[1] as u32);
            o.set_u32(0x00, ptrs[2] as u32);
            // 正典では fd18 配列の 0 化は無条件（モデルは有効時のみ）。
            o.set_u32(0x24, 0);
            o.set_u32(0x28, 0);
            o.set_u32(0x2c, 0);
        }
    })
}

/// canon 0x0058ef20: 大域マネージャ DAT_01073a08 を破棄する
/// （fo3_combat::vv103_lifecycle::destroy_global）。
/// 正典: DAT_01073a08 があれば delete して 0 にする。GameState 上の
/// 対応実体は 0x0058ee80 が ensure するマネージャ実在フラグ
/// （manager_present）であり、そのクリアがハンドルセルの 0 化に当たる。
pub fn slot_0058ef20() -> () {
    use fo3_combat::vv103_lifecycle::{destroy_global, GlobalSlot};
    with_state(|st| {
        let mut slot = GlobalSlot { value: if st.manager_present { Some(()) } else { None } };
        let mut destroyed = false;
        {
            let mut destroy = |_: ()| destroyed = true;
            destroy_global(&mut slot, &mut destroy);
        }
        if destroyed {
            st.manager_present = false;
        }
    })
}

/// canon 0x0059b5f0: 大域実体 DAT_01073c1c を破棄する
/// （fo3_combat::vv103_lifecycle::destroy_global_unconditional）。
/// 正典: DAT_01073c1c があれば delete して 0 にする単独ヒープ実体。
/// GameState 上では単独ヒープ実体は大域オブジェクトの子実体として
/// 保持されるため、末尾の子実体を対象に無条件破棄を行い、子列から
/// 外して実体を解放する。
pub fn slot_0059b5f0() -> () {
    use fo3_combat::vv103_lifecycle::{destroy_global_unconditional, GlobalSlot};
    with_state(|st| {
        let g = st.globals_obj;
        let target = st.obj(g).and_then(|o| o.children.last().copied());
        let mut slot = GlobalSlot { value: target };
        let mut destroyed: Option<u32> = None;
        {
            let mut destroy = |v: Option<u32>| destroyed = v;
            destroy_global_unconditional(&mut slot, &mut destroy);
        }
        if let Some(h) = destroyed {
            destroy_object(st, h);
            if let Some(o) = st.obj_mut(g) {
                o.children.retain(|&c| c != h);
            }
        }
    })
}

/// canon 0x0069d7d0: 大域参照を解放する
/// （fo3_gamebryo_core::reatk_b1_680000::m03::release_global_ref）。
/// 正典 FUN_0069d7d0: DAT_01077944 があればマネージャ DAT_0106ca70 へ
/// 管理呼び出し（FUN_00429640、引数は大域文字列と true, true）を行い、
/// 再確認してまだあれば参照を Drop して 0 にする。GameState 上の
/// 対応実体は global_ref_present（state の定義どおり本 VA の対象）。
/// 管理呼び出しはマネージャ内部への通知で、GameState 側の保持値は
/// 変えない。参照の Drop はモデルの present クリアが実体となる。
pub fn slot_0069d7d0() -> () {
    use fo3_gamebryo_core::reatk_b1_680000::m03::release_global_ref;
    with_state(|st| {
        let mut manager_called = false;
        let mut dropped = false;
        {
            let mut manager_call = || manager_called = true;
            let mut drop_ref = || dropped = true;
            release_global_ref(&mut st.global_ref_present, &mut manager_call, &mut drop_ref);
        }
        let _ = (manager_called, dropped);
    })
}

/// canon 0x006e8670: キーで対リストを検索し、同位置の対を除去する
/// （fo3_script::reatk_6e_b1d2::m01::remove_keyed_pair）。
/// 正典 FUN_006e8670: entries.Find(key) が無ければ false、あれば
/// entries と paired の同位置を RemoveAt して true。GameState の
/// paired_entries / paired_second がその対リスト。キーはポインタ幅
/// だが、対リストの保持形（u32）へ読み替える。
pub fn slot_006e8670(this: usize, a0: usize) -> bool {
    use fo3_script::reatk_6e_b1d2::m01::remove_keyed_pair;
    let _ = this;
    let key = a0 as u32;
    with_state(|st| {
        // 検索は複写した列に対して行い（除去前は実列と同一）、
        // 除去は実列の同位置へ行う。2 列は別フィールド借用で分ける。
        let entries = &mut st.paired_entries;
        let second = &mut st.paired_second;
        let snapshot = entries.clone();
        let mut find = move || snapshot.iter().position(|&v| v == key);
        let mut remove_entries = |i: usize| {
            if i < entries.len() {
                entries.remove(i);
            }
        };
        let mut remove_paired = |i: usize| {
            if i < second.len() {
                second.remove(i);
            }
        };
        remove_keyed_pair(&mut find, &mut remove_entries, &mut remove_paired)
    })
}

/// canon 0x006e8740: 値で対リストを検索し、同位置の対を除去する
/// （fo3_script::reatk_6e_b1d2::m01::remove_paired_entry）。
/// 正典 FUN_006e8740: first.Find(value) が無ければ false、あれば
/// first と second の同位置を Remove して true。除去順は
/// first → second。対象リストは 0x006e8670 と同じ対リスト
/// （state の定義どおり）。
pub fn slot_006e8740(this: usize, a0: usize) -> bool {
    use fo3_script::reatk_6e_b1d2::m01::remove_paired_entry;
    let _ = this;
    let value = a0 as u32;
    with_state(|st| {
        let first = &mut st.paired_entries;
        let second = &mut st.paired_second;
        let snapshot = first.clone();
        let mut find = move || snapshot.iter().position(|&v| v == value);
        let mut remove_first = |i: usize| {
            if i < first.len() {
                first.remove(i);
            }
        };
        let mut remove_second = |i: usize| {
            if i < second.len() {
                second.remove(i);
            }
        };
        remove_paired_entry(&mut find, &mut remove_first, &mut remove_second)
    })
}
