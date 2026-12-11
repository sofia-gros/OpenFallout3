//! 正典準拠の実装バッチ3の後半（rest 系・部品なしスロット）。
//! batch3.rs の補助関数と with_state 規約を共有する。

use super::{fx_set_u32, fx_set_u8, fx_u32, fx_u8, obj_set_u32, obj_u32};
use crate::state::with_state;
/// 正典 0x006a0250。ヒープ管理者 DAT_01090a78 の書込メソッドとして宣言と
/// 呼出（f3blk_00500000_o2.cpp の FUN_0051ea80、終了列）だけが存在し、
/// f3_decomp 内に定義は無い。呼出側はいずれも戻り値を使わない。
/// 生成形があれば実行する（現ツリーに生成形なし＝未実行、戻り値 0）。
pub fn slot_006a0250(_a0: i32, _a1: i32) -> i32 {
    with_state(|st| {
        crate::gentable::exec_generated(0x006a0250, &mut st.env);
    });
    0
}

/// 正典 0x006bd950。BST ハッシュマップ基底（f3blk_00400000_o2.cpp の
/// FUN_00402490: m_hashSize@+0x04、m_hashTable@+0x08、m_count@+0x0c、
/// m_copy@+0x10）の全件除去メソッドとして、各マップのデストラクタから
/// 呼ばれる。f3_decomp 内に定義は無く宣言だけが存在する。状態レベルでは
/// 件数を 0 にし、バケット表へのポインタを落とす。
/// 未実行: 各エントリ節の解放本体（定義不在のため）。
pub fn slot_006bd950(this: usize) {
    with_state(|st| {
        obj_set_u32(st, this, 0x0c, 0);
        obj_set_u32(st, this, 0x08, 0);
    });
}

/// 正典 0x006beb00（f3blk_006a0000_o2.cpp、Shutdown::FUN_006beb00）。
/// DAT_01079028 のビット0 が無ければ何もしない。ビット2 かつ
/// DAT_010790fc があれば DAT_01079110 の Stop を呼びビット2 を落とす。
/// 次に DAT_01079110／DAT_01079104／DAT_01079114／DAT_01079100／
/// DAT_010790fc／DAT_01079120 を（非 NULL なら）Release して 0 にし、
/// DAT_0107911c があればその +0x0c の内蔵インターフェースを Release
/// して 0 にし、最後にビット0 を落とす。
/// 未実行: Stop／Release（vtable 経由の呼出）。ポインタとフラグの
/// 更新は正典どおり行う。
pub fn slot_006beb00() {
    with_state(|st| {
        let mut flags = fx_u32(st, 0x0107_9028);
        if flags & 1 == 0 {
            return;
        }
        if flags & 2 != 0 && fx_u32(st, 0x0107_90fc) != 0 && fx_u32(st, 0x0107_9110) != 0 {
            flags &= !2u32;
            fx_set_u32(st, 0x0107_9028, flags);
        }
        for addr in [0x0107_9110u32, 0x0107_9104, 0x0107_9114] {
            if fx_u32(st, addr) != 0 {
                fx_set_u32(st, addr, 0);
            }
        }
        if fx_u32(st, 0x0107_911c) != 0 {
            fx_set_u32(st, 0x0107_911c, 0);
        }
        for addr in [0x0107_9100u32, 0x0107_90fc, 0x0107_9120] {
            if fx_u32(st, addr) != 0 {
                fx_set_u32(st, addr, 0);
            }
        }
        flags = fx_u32(st, 0x0107_9028);
        fx_set_u32(st, 0x0107_9028, flags & !1u32);
    });
}

/// 正典 0x006c3990（f3blk_006c0000_o2.cpp、ClearGlobalListsA::FUN_006c3990）。
/// DAT_010791ce を真にし FUN_006c1960(true) を呼ぶ。DAT_010792e8 を頭と
/// する RecordNode 列（data@+0x00、next@+0x04）を辿り、各 Record
/// （values.data@+0x04）の Payload を FUN_006c6e80 の後に解放して 0 にし、
/// Record 自体も values の FUN_006c1760 の後に解放する。次に頭を
/// FUN_006c8220 で空にする。DAT_0107931c の DataNode 列も data を解放
/// してから空にし、DAT_01079328 も空にする。
/// 未実行: FUN_006c1960、FUN_006c6e80、FUN_006c1760、ヒープ解放本体、
/// FUN_006c8220 の節解放本体（頭の data/next を 0 にする状態効果で代替）。
pub fn slot_006c3990() {
    with_state(|st| {
        fx_set_u8(st, 0x0107_91ce, 1);
        crate::gentable::exec_generated(0x006c1960, &mut st.env);
        let mut node: u32 = 0x0107_92e8;
        let mut guard: u32 = 0;
        while node != 0 && guard < 100_000 {
            guard += 1;
            let next = fx_u32(st, node + 4);
            let record = fx_u32(st, node);
            if next == 0 && record == 0 {
                break;
            }
            if record != 0 && fx_u32(st, record + 4) != 0 {
                fx_set_u32(st, record + 4, 0);
            }
            node = next;
        }
        fx_set_u32(st, 0x0107_92e8, 0);
        fx_set_u32(st, 0x0107_92e8 + 4, 0);
        let mut dnode: u32 = 0x0107_931c;
        guard = 0;
        while dnode != 0 && guard < 100_000 {
            guard += 1;
            let next = fx_u32(st, dnode + 4);
            let data = fx_u32(st, dnode);
            if next == 0 && data == 0 {
                break;
            }
            dnode = next;
        }
        fx_set_u32(st, 0x0107_931c, 0);
        fx_set_u32(st, 0x0107_931c + 4, 0);
        fx_set_u32(st, 0x0107_9328, 0);
        fx_set_u32(st, 0x0107_9328 + 4, 0);
    });
}

/// 正典 0x006e4fd0（f3blk_006e0000_o2.cpp、n6e4fd0::FUN_006e4fd0）。
/// NiPointer 大域 DAT_01075880／DAT_01075870／DAT_0107585c へ 0 を
/// 代入する。未実行: NiPointer 代入に伴う参照カウント減算と、0 になる
/// 場合の DeleteThis（仮想呼出）。代入自体は正典どおり行う。
pub fn slot_006e4fd0() {
    with_state(|st| {
        fx_set_u32(st, 0x0107_5880, 0);
        fx_set_u32(st, 0x0107_5870, 0);
        fx_set_u32(st, 0x0107_585c, 0);
    });
}

/// 正典 0x006ef260。文字列オブジェクト FUN_006ef370 の破棄メソッド
/// （デストラクタから呼ばれる。f3blk_00500000_o2.cpp に宣言のみ）。
/// f3_decomp 内に定義は無く、内部バッファのレイアウトも staging からは
/// 特定できないため、状態レベルの効果は持たない。
/// 未実行: 本体そのもの（定義不在）。
pub fn slot_006ef260(this: usize) {
    with_state(|st| {
        let _head = obj_u32(st, this, 0x00);
        crate::gentable::exec_generated(0x006ef260, &mut st.env);
    });
}

/// 正典 0x006ef370。文字列オブジェクトの構築メソッド
/// （f3blk_00500000_o2.cpp に宣言のみ、定義は f3_decomp 内に無い）。
/// a0 は fix 空間上の C 文字列のアドレス（終了列では DAT_00e113c4）。
/// 状態レベルでは、その文字列を this オブジェクトの text として保持する。
/// 未実行: 内部バッファ確保と長さフィールドの設定（定義不在のため）。
pub fn slot_006ef370(this: usize, a0: i32) {
    with_state(|st| {
        let addr = a0 as u32;
        let mut bytes: Vec<u8> = Vec::new();
        if addr != 0 {
            let mut i: u32 = 0;
            while i < 4096 {
                let b = fx_u8(st, addr + i);
                if b == 0 {
                    break;
                }
                bytes.push(b);
                i += 1;
            }
        }
        if let Some(o) = st.obj_mut(this as u32) {
            o.text = String::from_utf8_lossy(&bytes).into_owned();
        }
    });
}

/// 正典 0x007241b0（f3blk_00720000_o2.cpp、Owner_7241b0::FUN_007241b0）。
/// this の slots[2]（+0x00／+0x04）について、非 NULL なら Release
/// （flag48@+0x48 を 1 にし、relCounter@+0x30 の ReleaseSemaphore と
/// カウント加算）、wtCounter@+0x3c の WaitAndRelease（待機とカウント
/// 減算）、delete の順に行い、スロットを 0 にする。スロットは fix
/// 空間上の実体として読み書きする。
/// 未実行: ReleaseSemaphore／WaitForSingleObject の OS 呼出と delete の
/// デストラクタ本体。フラグとカウンタとスロットの更新は正典どおり。
pub fn slot_007241b0(this: usize) {
    with_state(|st| {
        for i in 0..2usize {
            let slot = obj_u32(st, this, i * 4);
            if slot == 0 {
                continue;
            }
            fx_set_u8(st, slot + 0x48, 1);
            let rel = fx_u32(st, slot + 0x30);
            fx_set_u32(st, slot + 0x30, rel.wrapping_add(1));
            let wt = fx_u32(st, slot + 0x3c);
            fx_set_u32(st, slot + 0x3c, wt.wrapping_sub(1));
            obj_set_u32(st, this, i * 4, 0);
        }
    });
}

/// 正典 0x007a91b0（f3blk_007a0000_o2.cpp、Shutdown7a91::FUN_007a91b0）。
/// FUN_00796470／FUN_0079dea0／FUN_007a66b0／FUN_0079cba0 をこの順で
/// 呼び、DAT_0108c988 を delete して 0 にする。4 関数は背骨外のため
/// 生成形で試みる（現ツリーに生成形なし＝未実行）。
/// 未実行: delete のデストラクタ（Object の FUN_007a7c60）本体。
/// ポインタの 0 化は正典どおり行う。
pub fn slot_007a91b0() {
    with_state(|st| {
        for va in [0x00796470u32, 0x0079dea0, 0x007a66b0, 0x0079cba0] {
            crate::gentable::exec_generated(va, &mut st.env);
        }
        if fx_u32(st, 0x0108_c988) != 0 {
            fx_set_u32(st, 0x0108_c988, 0);
        }
    });
}

/// 正典 0x00829880。f3_decomp 内に定義は無く、宣言（f3blk_006e0000_o2.cpp）
/// と終了列からの呼出だけが存在する。生成形があれば実行する
/// （現ツリーに生成形なし＝未実行）。
pub fn slot_00829880() {
    with_state(|st| {
        crate::gentable::exec_generated(0x00829880, &mut st.env);
    });
}

/// 正典 0x0084c0d0。f3_decomp 内に定義は無く、宣言（f3blk_006e0000_o2.cpp）
/// と、DAT_010904f8 が非 NULL のときだけという終了列の呼出条件だけが
/// 存在する。生成形があれば実行する（現ツリーに生成形なし＝未実行）。
pub fn slot_0084c0d0() {
    with_state(|st| {
        crate::gentable::exec_generated(0x0084c0d0, &mut st.env);
    });
}

/// 正典 0x0089f910。f3_decomp 内に定義は無く、宣言（f3blk_006e0000_o2.cpp）
/// と終了列からの呼出だけが存在する。生成形があれば実行する
/// （現ツリーに生成形なし＝未実行）。
pub fn slot_0089f910() {
    with_state(|st| {
        crate::gentable::exec_generated(0x0089f910, &mut st.env);
    });
}

/// 正典 0x00ab5ca0（f3blk_00aa0000_o2.cpp、FUN_00ab5ca0）。
/// DAT_0116eb38 が真なら FUN_00aba5b0／FUN_00ab0f20／FUN_00ab0400／
/// FUN_00ab8440／FUN_00aba1b0／FUN_00ab7d10／FUN_00aa6130 をこの順で
/// 呼び、DAT_0116eb38 を 0 にする。7 関数は背骨外のため生成形で試みる
/// （現ツリーに生成形なし＝未実行）。フラグの 0 化は正典どおり行う。
pub fn slot_00ab5ca0() {
    with_state(|st| {
        if fx_u8(st, 0x0116_eb38) != 0 {
            for va in [
                0x00aba5b0u32, 0x00ab0f20, 0x00ab0400, 0x00ab8440, 0x00aba1b0, 0x00ab7d10,
                0x00aa6130,
            ] {
                crate::gentable::exec_generated(va, &mut st.env);
            }
            fx_set_u8(st, 0x0116_eb38, 0);
        }
    });
}

/// 正典 0x00af0de0。描画ターゲット管理者（DAT_0116ef98）のメソッドとして
/// 宣言と呼出（f3blk_00460000_o2.cpp／f3blk_00480000_o2.cpp／終了列）だけが
/// 存在し、f3_decomp 内に定義は無い。終了列では各描画ターゲットに
/// 対して呼ばれた直後に参照が ClearTarget される位置にある。
/// 生成形があれば実行する（現ツリーに生成形なし＝未実行）。
pub fn slot_00af0de0(this: usize, a0: usize) {
    with_state(|st| {
        let _mgr = obj_u32(st, this, 0x00);
        let _target = a0;
        crate::gentable::exec_generated(0x00af0de0, &mut st.env);
    });
}

/// 正典 0x00b458f0（f3twins/small_11060552_37.cpp、FUN_00b458f0）。
/// DAT_01177d1c が真なら FUN_00ad2c70／FUN_00aef4d0 をこの順で呼び、
/// DAT_01177d1c を 0 にする。2 関数は背骨外のため生成形で試みる
/// （現ツリーに生成形なし＝未実行）。フラグの 0 化は正典どおり行う。
pub fn slot_00b458f0() {
    with_state(|st| {
        if fx_u8(st, 0x0117_7d1c) != 0 {
            for va in [0x00ad2c70u32, 0x00aef4d0] {
                crate::gentable::exec_generated(va, &mut st.env);
            }
            fx_set_u8(st, 0x0117_7d1c, 0);
        }
    });
}
