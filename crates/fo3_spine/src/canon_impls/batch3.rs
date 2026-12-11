//! 正典準拠の実装バッチ3（rest 系・部品なしスロット）。
//! 出典は f3_decomp の staging 単位（関数ごとに doc へ明記）。
//! 大域セルは Env の fix 空間（アドレス＝オフセット）、this のフィールドは
//! Object のバイト列（正典オフセット）で読み書きする。仮想呼出・背骨外の
//! 関数呼出は、生成形があれば gentable 経由で試み、それ以外は状態レベルの
//! 効果のみ行い、未実行の呼出先を各関数の doc に明記する。

use crate::state::{with_state, GameState};

/// fix 空間の u32 を読む。
pub(crate) fn fx_u32(st: &GameState, addr: u32) -> u32 {
    st.env.fix::<u32>(addr)
}

/// fix 空間の u8 を読む。
pub(crate) fn fx_u8(st: &GameState, addr: u32) -> u8 {
    st.env.fix::<u8>(addr)
}

/// fix 空間への書込範囲を確保する（set_fix は fixture 内でのみ有効なため）。
pub(crate) fn fx_ensure(st: &mut GameState, addr: u32, n: u32) {
    let need = (addr + n) as usize;
    if st.env.fixture.len() < need {
        st.env.fixture.resize(need, 0);
    }
}

/// fix 空間の u32 を書く。
pub(crate) fn fx_set_u32(st: &mut GameState, addr: u32, v: u32) {
    fx_ensure(st, addr, 4);
    st.env.set_fix::<u32>(addr, v);
}

/// fix 空間の u8 を書く。
pub(crate) fn fx_set_u8(st: &mut GameState, addr: u32, v: u8) {
    fx_ensure(st, addr, 1);
    st.env.set_fix::<u8>(addr, v);
}

/// this オブジェクトの u32 フィールドを読む（無ければ 0）。
pub(crate) fn obj_u32(st: &GameState, this: usize, off: usize) -> u32 {
    st.obj(this as u32).map(|o| o.u32_at(off)).unwrap_or(0)
}

/// this オブジェクトの u32 フィールドを書く。
pub(crate) fn obj_set_u32(st: &mut GameState, this: usize, off: usize, v: u32) {
    if let Some(o) = st.obj_mut(this as u32) {
        o.set_u32(off, v);
    }
}

/// 正典 0x00405170（f3blk_00400000_o2.cpp、FUN_00405170）。
/// DAT_0106c778 を頭とする List896（item@+0、next@+4）を辿り、各要素へ
/// slot10(1) を送った後、リストを FUN_006c8220 で空にする。
/// 未実行: Item896::slot10（仮想呼出）、FUN_006c8220 の節解放本体
/// （ここでは全節の item/next を 0 にする状態効果で代替する）。
pub fn slot_00405170() {
    with_state(|st| {
        let mut nodes: Vec<u32> = Vec::new();
        let mut node: u32 = 0x0106_c778;
        let mut guard: u32 = 0;
        while node != 0 && guard < 100_000 {
            guard += 1;
            let item = fx_u32(st, node);
            if item == 0 {
                break;
            }
            nodes.push(node);
            node = fx_u32(st, node + 4);
        }
        for n in nodes {
            fx_set_u32(st, n, 0);
            fx_set_u32(st, n + 4, 0);
        }
    });
}

/// 正典 0x00431ba0（f3blk_00420000_o2.cpp、Owner::FUN_00431ba0）。
/// DAT_0116d138 へ開始通知し、this のマップ群（+0x08／+0x10／+0x18）を
/// FUN_00749780 の反復子で走査して各値を FUN_00427340(value, 0) へ渡し、
/// +0x0c の FUN_00431400(0)、DAT_0116d138 の v50／FUN_00aa2840 で閉じる。
/// 未実行: 上記すべて（背骨外呼出と仮想呼出。マップ節の内部レイアウトは
/// 正典 staging が示さないため、状態レベルの効果は持たない）。
pub fn slot_00431ba0(this: usize) {
    with_state(|st| {
        let _maps = [
            obj_u32(st, this, 0x08),
            obj_u32(st, this, 0x10),
            obj_u32(st, this, 0x18),
        ];
        let _sub = obj_u32(st, this, 0x0c);
    });
}

/// 正典 0x004340e0（f3blk_00420000_o2.cpp、FUN_004340e0）。
/// FUN_00587500／FUN_00593d70／FUN_00597b50／FUN_004a3ab0／FUN_004918b0 を
/// この順で呼ぶだけの関数。いずれも背骨スロットではないため、生成形が
/// あれば gentable 経由で実行する（現ツリーには生成形なし＝未実行）。
pub fn slot_004340e0() {
    with_state(|st| {
        for va in [0x00587500u32, 0x00593d70, 0x00597b50, 0x004a3ab0, 0x004918b0] {
            crate::gentable::exec_generated(va, &mut st.env);
        }
    });
}

/// 正典 0x0046b710。f3_decomp 内に定義は無く、宣言（f3blk_006e0000_o2.cpp）
/// と終了列からの呼出だけが存在する。生成形があれば実行する（現ツリーに
/// 生成形なし＝未実行）。終了列では FUN_006beb00 の後、音響系の破棄
/// （0x0056a290）より前に呼ばれる位置だけが正典から分かる。
pub fn slot_0046b710() {
    with_state(|st| {
        crate::gentable::exec_generated(0x0046b710, &mut st.env);
    });
}

/// 正典 0x0048f9b0。f3_decomp 内に定義は無く、宣言（f3blk_00480000_o2.cpp／
/// f3blk_006e0000_o2.cpp）と呼出だけが存在する。生成形があれば実行する
/// （現ツリーに生成形なし＝未実行）。
pub fn slot_0048f9b0() {
    with_state(|st| {
        crate::gentable::exec_generated(0x0048f9b0, &mut st.env);
    });
}

/// 正典 0x004c0cc0。f3_decomp 内に定義は無く、宣言（f3blk_006e0000_o2.cpp）
/// と終了列からの呼出だけが存在する。生成形があれば実行する（現ツリーに
/// 生成形なし＝未実行）。
pub fn slot_004c0cc0() {
    with_state(|st| {
        crate::gentable::exec_generated(0x004c0cc0, &mut st.env);
    });
}

/// 正典 0x00539fa0（f3blk_00520000_o2.cpp、Owner539fa0::FUN_00539fa0）。
/// source を this の path（+0x04、260 バイト）へ strcpy_s し（NULL なら
/// path[0]=0）、vtable の open(this, true) が成功したら process を呼び
/// close して、その成否を返す。背骨規約では source はオブジェクト
/// ハンドルで、その text を文字列本体として読む。
/// 未実行: vtable の open／process／close（仮想呼出）。開く実体が無いため
/// 正典の成功列は成立せず、戻り値は false になる。
pub fn slot_00539fa0(this: usize, a0: usize) -> bool {
    with_state(|st| {
        let src: Option<String> = if a0 == 0 {
            None
        } else {
            st.obj(a0 as u32).map(|o| o.text.clone())
        };
        if let Some(o) = st.obj_mut(this as u32) {
            match &src {
                None => o.set_u8(0x04, 0),
                Some(s) => {
                    let bytes = s.as_bytes();
                    let n = bytes.len().min(259);
                    for (i, b) in bytes[..n].iter().enumerate() {
                        o.set_u8(0x04 + i, *b);
                    }
                    o.set_u8(0x04 + n, 0);
                }
            }
        }
        false
    })
}

/// 正典 0x0056a290（f3blk_00560000_o2.cpp、FUN_0056a290）。
/// DAT_010727a8 と DAT_010727a4 が非 NULL なら Dispose して 0 にする。
/// 未実行: 各 Dispose（仮想呼出）。ポインタの 0 化は正典どおり行う。
pub fn slot_0056a290() {
    with_state(|st| {
        if fx_u32(st, 0x0107_27a8) != 0 {
            fx_set_u32(st, 0x0107_27a8, 0);
        }
        if fx_u32(st, 0x0107_27a4) != 0 {
            fx_set_u32(st, 0x0107_27a4, 0);
        }
    });
}

/// 正典 0x0056ca20（f3blk_00560000_o2.cpp、FUN_0056ca20）。
/// DAT_01072854 と DAT_01072850 が非 NULL なら delete して 0 にする。
/// 未実行: 各 delete のデストラクタ本体。ポインタの 0 化は正典どおり行う。
pub fn slot_0056ca20() {
    with_state(|st| {
        if fx_u32(st, 0x0107_2854) != 0 {
            fx_set_u32(st, 0x0107_2854, 0);
        }
        if fx_u32(st, 0x0107_2850) != 0 {
            fx_set_u32(st, 0x0107_2850, 0);
        }
    });
}

/// 正典 0x005e9a60（f3blk_005e0000_o2.cpp、Obj::FUN_005e9a60）。
/// FUN_005e8d50 を呼び、+0xbc と +0xc0 の所有ポインタを Delete(1) して
/// 0 にし、+0xc4 のハンドルを管理者（FUN_00bce1f0）へ FUN_00bce350／
/// FUN_00bce370 の順で渡す。
/// 未実行: FUN_005e8d50、Delete（仮想呼出）、FUN_00bce350／FUN_00bce370。
/// ポインタの 0 化は正典どおり行う。
pub fn slot_005e9a60(this: usize) {
    with_state(|st| {
        crate::gentable::exec_generated(0x005e8d50, &mut st.env);
        if obj_u32(st, this, 0xbc) != 0 {
            obj_set_u32(st, this, 0xbc, 0);
        }
        if obj_u32(st, this, 0xc0) != 0 {
            obj_set_u32(st, this, 0xc0, 0);
        }
        let _handle = obj_u32(st, this, 0xc4);
    });
}

/// 正典 0x00609300（f3blk_00600000_o2.cpp、ResourceHandleOwner::FUN_00609300）。
/// this の handle（+0x00）を管理者（FUN_00bce1f0）へ FUN_00bce350／
/// FUN_00bce370 の順で渡し、handle があれば FUN_00609190 を呼んでヒープ
/// （DAT_01090a78）へ解放し、handle を 0 にする。
/// 未実行: FUN_00bce350／FUN_00bce370／FUN_00609190 とヒープ解放本体。
/// handle の 0 化は正典どおり行う。
pub fn slot_00609300(this: usize) {
    with_state(|st| {
        let _current = obj_u32(st, this, 0x00);
        obj_set_u32(st, this, 0x00, 0);
    });
}

/// 正典 0x00619140（f3blk_00600000_o2.cpp、FUN_00619140）。
/// DAT_01075b24（State344*）が存在し、その enabled（+0x00）が真なら
/// FUN_00629bf0 を呼ぶ。FUN_00629bf0 は背骨外のため生成形で試みる
/// （現ツリーに生成形なし＝未実行）。
pub fn slot_00619140() {
    with_state(|st| {
        let state = fx_u32(st, 0x0107_5b24);
        if state != 0 && fx_u8(st, state) != 0 {
            crate::gentable::exec_generated(0x00629bf0, &mut st.env);
        }
    });
}

/// 正典 0x0061aef0（f3blk_00600000_o2.cpp、FUN_0061aef0）。
/// DAT_01075b24 が無効（NULL または active@+0x00 が偽）なら即戻る。
/// 有効なら FUN_00beaf00 で要素 1003／1002／1035／1023 を引き、各要素を
/// Hide し、再び有効なら FUN_0063a400、DAT_010770ac の flags（+0x1a0）の
/// ビット0 が立てば FUN_0067c5a0(1)、最後に this の FUN_0061eb80(0)。
/// 未実行: FUN_00beaf00、Hide（仮想呼出）、FUN_0063a400、FUN_0067c5a0、
/// FUN_0061eb80（いずれも背骨外）。判定に使う状態読み取りは正典どおり。
pub fn slot_0061aef0() {
    with_state(|st| {
        let g = fx_u32(st, 0x0107_5b24);
        if g == 0 || fx_u8(st, g) == 0 {
            return;
        }
        let other = fx_u32(st, 0x0107_70ac);
        let _flag = other != 0 && (fx_u8(st, other + 0x1a0) & 1) != 0;
    });
}

/// 正典 0x0061cfd0（f3blk_00600000_o2.cpp、FUN_0061cfd0）。
/// DAT_01075a09 を真にして、DAT_01075b24 の owner（+0x9c）のタイル一覧
/// （Owner+0x04 の TileList、head@+0x00、Node は next@+0x00／element@+0x08）
/// を走査し、タイルの種別 ID に応じて一覧から削除し、最後に
/// DAT_01075a09 を偽へ戻す。ID 1002／1003／1004／1007／1023／1035 は保持、
/// 1060 は条件付き、1013 は FUN_00468fb0 が真のときだけ削除、その他は削除。
/// 未実行: FUN_00beab90（タイルのメニュー取得）と GetID（仮想呼出）が
/// 背骨外で取得できないため、削除分岐自体は未実行。フラグの真→偽の
/// 遷移と一覧の走査だけを正典どおり行う。
pub fn slot_0061cfd0(_a0: i32) {
    with_state(|st| {
        fx_set_u8(st, 0x0107_5a09, 1);
        let ui = fx_u32(st, 0x0107_5b24);
        if ui != 0 {
            let owner = fx_u32(st, ui + 0x9c);
            if owner != 0 {
                let mut pos = fx_u32(st, owner + 0x04);
                let mut guard: u32 = 0;
                while pos != 0 && guard < 100_000 {
                    guard += 1;
                    let next = fx_u32(st, pos);
                    let _tile = fx_u32(st, pos + 0x08);
                    pos = next;
                }
            }
        }
        fx_set_u8(st, 0x0107_5a09, 0);
    });
}

pub mod batch3_b;
pub use batch3_b::*;
