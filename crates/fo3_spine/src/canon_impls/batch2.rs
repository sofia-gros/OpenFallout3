//! 正典準拠の実装バッチ2（init 系・部品なしスロット）。
//! 出典は各関数の doc コメントに記す。呼出先が背骨スロットにも生成
//! テーブルにも無い場合は、その呼出を未実行として doc に明記し、
//! 状態レベルの効果のみを行う（背骨の未配線スタブは panic するため
//! call_va は使わず、生成テーブルは exec_generated で試みる）。

use std::sync::Mutex;

use crate::state::{with_state, GameState, ObjKind, Object};

/// u16 フィールドを読む（オブジェクトのバイト列、正典レイアウト）。
pub(super) fn rd16(o: &Object, off: usize) -> u16 {
    u16::from_le_bytes([o.u8_at(off), o.u8_at(off + 1)])
}

/// u16 フィールドを書く。
pub(super) fn wr16(o: &mut Object, off: usize, v: u16) {
    let b = v.to_le_bytes();
    o.set_u8(off, b[0]);
    o.set_u8(off + 1, b[1]);
}

/// fix 空間の C 文字列を最大 max バイトまで読む。
pub(super) fn fix_bytes(env: &fo3_generated::Env, addr: u32, max: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for i in 0..max {
        let b: u8 = env.fix(addr + i as u32);
        if b == 0 {
            break;
        }
        out.push(b);
    }
    out
}

/// fix 空間へ文字列を書く（strcpy_s 相当: 容量 cap、終端 NUL 付き）。
pub(super) fn fix_write_str(env: &mut fo3_generated::Env, addr: u32, bytes: &[u8], cap: usize) {
    let n = bytes.len().min(cap.saturating_sub(1));
    for i in 0..n {
        env.set_fix(addr + i as u32, bytes[i]);
    }
    env.set_fix(addr + n as u32, 0u8);
}

/// 関数内 static 実体のハンドル（正典の function-local static に対応）。
/// 初回呼出時にオブジェクトを生成して保持し、以後は同じハンドルを返す。
pub(super) fn singleton(cell: &'static Mutex<u32>, size: usize) -> u32 {
    let cur = *cell.lock().unwrap();
    if cur != 0 {
        return cur;
    }
    let h = with_state(|st| st.alloc_obj(ObjKind::Generic, size));
    *cell.lock().unwrap() = h;
    h
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の FUN_006e5720。
/// DAT_0116f20e が真なら一組目の f32 大域群を、偽なら二組目を転写し、
/// 最後に DAT_0116ef9c（Provider）→ context（+8）→ target（+0x30）の
/// Target::Set(DAT_00f5fd84) を行う（value は target+0x58、dirty は +5）。
pub fn slot_006e5720() {
    with_state(|st| {
        let e = &mut st.env;
        if e.fix::<bool>(0x0116f20e) {
            let v: f32 = e.fix(0x0106f97c);
            e.set_fix(0x01067f04, v);
            let v: f32 = e.fix(0x0106f9c4);
            e.set_fix(0x01067f08, v);
            let v: f32 = e.fix(0x0106fc68);
            e.set_fix(0x011760dc, v);
            let v: f32 = e.fix(0x0106fadc);
            e.set_fix(0x011760e0, v);
        } else {
            let v: f32 = e.fix(0x0106f7c8);
            e.set_fix(0x011760dc, v);
            let v: f32 = e.fix(0x0106fc5c);
            e.set_fix(0x011760e0, v);
            let v: f32 = e.fix(0x0106f83c);
            e.set_fix(0x01067f04, v);
            let v: f32 = e.fix(0x0106fba8);
            e.set_fix(0x01067f08, v);
        }
        let value: f32 = e.fix(0x00f5fd84);
        let prov: u32 = e.fix(0x0116ef9c);
        if prov != 0 {
            let ctx: u32 = e.fix(prov + 8);
            if ctx != 0 {
                let tgt: u32 = e.fix(ctx + 0x30);
                if tgt != 0 {
                    e.set_fix(tgt + 0x58, value);
                    e.set_fix(tgt + 5, 1u8);
                }
            }
        }
    });
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の FUN_006e7db0
/// （const char* apCellName, Point68* apPos）。開始セルを読み込んで
/// プレイヤーを配置する処理であり、文字列→数値変換ではない（対応
/// 競合の決着済み案件）。判定済みモデル
/// fo3_script::reatk_6e_b1c::m11::starting_cell に正典トレースを委ね、
/// 入力は実状態から供給する: a0 はセル名文字列（fix 空間）、a1 は
/// 座標実体 Point68{x,y,z: f32}、開始セル系の設定文字列は INI の
/// SStartingCell / SStartingCellX / SStartingCellY / SStartingWorld。
/// 未実行の呼出先: DataHandler の GetCellByName / GetWorldSpaceForCell /
/// GetContainingCell / GetWorldSpaces / GetCellAtCoords、TES の
/// AssignWorldSpace / SetPosition / SetInteriorCell / LoadArea、
/// Sky の FUN_0047b860、Warning68、DataHandler の FUN_0043cd60。
/// 現在の実状態にはセル／ワールドの実体が無いため各検索は None となり、
/// モデルの log に記録される呼出は全て未実行に留まる。
pub fn slot_006e7db0(a0: usize, a1: usize) {
    with_state(|st| {
        let name_arg = if a0 == 0 {
            None
        } else {
            Some(String::from_utf8_lossy(&fix_bytes(&st.env, a0 as u32, 4096)).into_owned())
        };
        let mut pos = [0.0f32; 3];
        if a1 != 0 {
            for i in 0..3 {
                pos[i] = st.env.fix::<f32>(a1 as u32 + (i * 4) as u32);
            }
        }
        let m = fo3_script::reatk_6e_b1c::m11::StartCellEnv {
            name_arg,
            starting_cell: st.ini.get_str("General", "SStartingCell", ""),
            starting_x: st.ini.get_str("General", "SStartingCellX", ""),
            starting_y: st.ini.get_str("General", "SStartingCellY", ""),
            starting_world: st.ini.get_str("General", "SStartingWorld", ""),
            cell_by_name: None,
            world_for_cell: None,
            world_list: Vec::new(),
            cell_at_coords: None,
            containing_cell_strict: None,
            containing_cell_loose: None,
            interior: false,
            cell_pos: (0, 0),
            parent_world: 0,
        };
        let mut log = Vec::new();
        fo3_script::reatk_6e_b1c::m11::starting_cell(&m, &mut pos, &mut log);
        if a1 != 0 {
            for i in 0..3 {
                st.env.set_fix(a1 as u32 + (i * 4) as u32, pos[i]);
            }
        }
    });
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の Obj6eb::FUN_006eb0c0(int,int)。
/// index = first.count とし、first / second の両配列へ InsertAt(index, 値)
/// して index を返す。配列は this+0xAD4（first）/ this+0xAE4（second）に
/// あり、各 16 バイト: data +0、capacity u16 +8、count u16 +10、
/// growBy u16 +14。未実行の呼出先: FUN_00555790（容量拡張）と
/// FUN_005b3880（要素書込の実体）— 状態レベルでは data 配列への直接
/// 書込と count の伸長で置き換える。
pub fn slot_006eb0c0(this: usize, a0: i32, a1: i32) -> u32 {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let (index, d0, d1) = match st.obj(h) {
            Some(o) => (rd16(o, 0xAD4 + 10) as u32, o.u32_at(0xAD4), o.u32_at(0xAE4)),
            None => return 0,
        };
        if d0 != 0 {
            st.env.set_fix(d0 + index * 4, a0);
        }
        if d1 != 0 {
            st.env.set_fix(d1 + index * 4, a1);
        }
        if let Some(o) = st.obj_mut(h) {
            for base in [0xAD4usize, 0xAE4] {
                if index as u16 >= rd16(o, base + 10) {
                    wr16(o, base + 10, index as u16 + 1);
                }
            }
        }
        index
    })
}

/// 正典: f3staging/f3blk_006e0000_o2.cpp の Ownerb130::FUN_006eb130
/// （void*, void*）。index = first.size とし、first / second へ
/// Store(index, &値) して index を返す。配列は this+0xAF4（first）/
/// this+0xB04（second）にあり、各 16 バイト: data +4、capacity u16 +8、
/// size u16 +10、growth u16 +14。未実行の呼出先: FUN_00555790
/// （容量拡張）と FUN_005b3880（要素書込の実体）— 状態レベルでは
/// data 配列への直接書込と size の伸長で置き換える。
pub fn slot_006eb130(this: usize, a0: usize, a1: u32) -> u32 {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let (index, d0, d1) = match st.obj(h) {
            Some(o) => (rd16(o, 0xAF4 + 10) as u32, o.u32_at(0xAF4 + 4), o.u32_at(0xB04 + 4)),
            None => return 0,
        };
        if d0 != 0 {
            st.env.set_fix(d0 + index * 4, a0 as u32);
        }
        if d1 != 0 {
            st.env.set_fix(d1 + index * 4, a1);
        }
        if let Some(o) = st.obj_mut(h) {
            for base in [0xAF4usize, 0xB04] {
                if index as u16 >= rd16(o, base + 10) {
                    wr16(o, base + 10, index as u16 + 1);
                }
            }
        }
        index
    })
}

/// 正典: f3staging/f3blk_00720000_o2.cpp の TaskThreadSet_724a80::
/// FUN_00724a80。DAT_0106cd30（プロセッサ数相当）が 2 超なら
/// FUN_00724220(0, DAT_0107b02c, 0x007246b0, "AI Linear Task Thread 1",
/// 0x10000) と FUN_00724220(1, DAT_0107b014, 0x007248d0,
/// "AI Linear Task Thread 2", 0x20000) を、そうでなければ
/// FUN_00724220(0, DAT_0107b02c, 0x00724550, "AI Linear Task Thread",
/// 0x10000) を呼ぶ。最後に DAT_0107af80 = *(threads[0] + 0x24)。
/// 未実行の呼出先: FUN_00724220（スレッド生成そのもの）。状態レベル
/// では DAT_0107af80 への書込のみを行う（this の threads は +0/+4/+8）。
pub fn slot_00724a80(this: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let _processors: i32 = st.env.fix(0x0106cd30);
        let t0 = st.obj(h).map(|o| o.u32_at(0)).unwrap_or(0);
        let v: u32 = if t0 != 0 { st.env.fix(t0 + 0x24) } else { 0 };
        st.env.set_fix(0x0107af80, v);
    });
}

/// 正典: f3staging/f3blk_00760000_o2.cpp の IdleAnimLoader::FUN_00772750。
/// DAT_00f5ea28 のパス（fix 空間）の末尾要素を "IdleAnims" に置換した
/// パスと、末尾を "\Locomotion\IdleAnims" 等 5 種の接尾辞に置換した
/// パスを DAT_010721b8 のレジストリへ Register(path, 0, 0) し、次に
/// GetPath() のパスについても同様に 6 種を登録する（2 組目は
/// Toddler の代わりに Child）。未実行の呼出先: Register 本体、
/// TlsGuard の ctor/dtor、GetPath（状態レベルでは this の text を
/// その戻りとして使う）。文字列操作（FUN_00c007fc = strcpy_s 相当、
/// FUN_00c010d0 = strrchr 相当）は局所バッファ上で正典通りに行う。
pub fn slot_00772750(this: usize) {
    with_state(|st| {
        let base1 = fix_bytes(&st.env, 0x00f5ea28, 0x104);
        let mut built: Vec<Vec<u8>> = Vec::new();
        if let Some(sep) = base1.iter().rposition(|&b| b == 0x5c) {
            let mut p = base1[..=sep].to_vec();
            p.extend_from_slice(b"IdleAnims");
            built.push(p);
            for suf in [
                "\\Locomotion\\IdleAnims",
                "\\Locomotion\\Hurt\\IdleAnims",
                "\\Locomotion\\Male\\IdleAnims",
                "\\Locomotion\\Female\\IdleAnims",
                "\\Locomotion\\Toddler\\IdleAnims",
            ] {
                let mut p = base1[..sep].to_vec();
                p.extend_from_slice(suf.as_bytes());
                built.push(p);
            }
        }
        let base2 = st
            .obj(GameState::handle_of(this))
            .map(|o| o.text.clone().into_bytes())
            .unwrap_or_default();
        if let Some(sep) = base2.iter().rposition(|&b| b == 0x5c) {
            for suf in [
                "\\Locomotion\\IdleAnims",
                "\\Locomotion\\Hurt\\IdleAnims",
                "\\Locomotion\\Male\\IdleAnims",
                "\\Locomotion\\Female\\IdleAnims",
                "\\Locomotion\\Child\\IdleAnims",
            ] {
                let mut p = base2[..sep].to_vec();
                p.extend_from_slice(suf.as_bytes());
                built.push(p);
            }
        }
        // built の各パスへの Register(path, 0, 0) は未実行（上記 doc）。
        let _ = built;
    });
}

/// 正典: f3staging/f3blk_00780000_o2.cpp の OwnerX::FUN_0078cf20。
/// this のレイアウト: actors +8、first u32 +0x20、end u32 +0x30、
/// sub +4。まず g_timeX の getter 4 件（FUN_006e2a90 / 006e2a10 /
/// 006e2a40 / 006e2a60）の結果を g_outF / g_outA / g_outB / g_outC へ
/// 代入し、次に actors[first..end] を走査して各 Actor へ処理する。
/// 未実行の呼出先: 上記 getter 4 件と代入、Actor の Check() /
/// TestBit5() / sub9c.Count(16)、FUN_005166a0(a, a->unk40)、
/// FUN_006fc9a0(0)、FUN_006fd990(2)、sub.FUN_0078ba80(a, 3)。
/// 状態レベルでは走査と Actor フィールド（+0x40 / +0x1c / +0x60）の
/// 読取のみを行う。
pub fn slot_0078cf20(this: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let (actors, first, end) = match st.obj(h) {
            Some(o) => (o.u32_at(8), o.u32_at(0x20), o.u32_at(0x30)),
            None => return,
        };
        let mut i = first;
        while i < end {
            let a: u32 = if actors != 0 { st.env.fix(actors + i * 4) } else { 0 };
            if a != 0 {
                let _unk40: i32 = st.env.fix(a + 0x40);
                let _unk1c: i32 = st.env.fix(a + 0x1c);
                let _unk60: i32 = st.env.fix(a + 0x60);
            }
            i += 1;
        }
    });
}


/// 後半の実装（007f9140 以降）は batch2_b に置く。
mod batch2_b;
pub use batch2_b::{
    slot_007f9140, slot_007f92a0, slot_00829290, slot_0089f850, slot_00aa4b30,
    slot_00aa5d90, slot_00aa5dc0, slot_00aa5df0, slot_00aa5e20, slot_00aa65e0,
    slot_00ab5c60, slot_00b458d0, slot_00bc7cc0, slot_00bc8140, slot_00bccee0,
    slot_00bce1f0, slot_00bfc3f0, slot_00c24b70,
};
