//! 正典準拠の実装バッチ1（init 系・部品なしスロット）。
//! 出典は f3_decomp（Fallout3.exe v1.7.0.3 の逆コンパイル）。
//! 大域セル（DAT_）は st.env の fix 空間（アドレス＝オフセット）で読み書きし、
//! this のフィールドは st.obj(ハンドル) のバイト列を正典オフセットで読み書きする。
//! 背骨にも生成コードにも無い呼出先は実行せず、各関数の doc に明記する。

pub mod batch1_b;

use crate::state::{with_state, GameState, ObjKind};

/// ハンドルのオブジェクトから u32 フィールドを読む（無ければ 0）。
pub(crate) fn obj_u32(st: &GameState, handle: u32, off: usize) -> u32 {
    st.obj(handle).map(|o| o.u32_at(off)).unwrap_or(0)
}

/// fix 空間の C 文字列を読む。
pub(crate) fn read_cstr_fix(st: &GameState, addr: u32) -> String {
    let len = st.env.fix_strlen(addr) as usize;
    let start = addr as usize;
    if start + len <= st.env.fixture.len() {
        String::from_utf8_lossy(&st.env.fixture[start..start + len]).into_owned()
    } else {
        String::new()
    }
}

/// fix 空間へ C 文字列（NUL 終端付き）を書く。バッファ範囲外には書かない。
pub(crate) fn write_cstr_fix(st: &mut GameState, addr: u32, text: &str, max: usize) {
    let start = addr as usize;
    if start >= st.env.fixture.len() {
        return;
    }
    let avail = (st.env.fixture.len() - start).min(max);
    let bytes = text.as_bytes();
    let n = bytes.len().min(avail.saturating_sub(1));
    st.env.fixture[start..start + n].copy_from_slice(&bytes[..n]);
    if avail > 0 {
        st.env.fixture[start + n] = 0;
    }
}

/// 静的シングルトンの状態レベル表現: タグ付きオブジェクトを一度だけ確保する。
pub(crate) fn singleton_by_tag(st: &mut GameState, tag: &str) -> u32 {
    if let Some((i, _)) = st.objects.iter().enumerate().find(|(_, o)| o.text == tag) {
        return (i + 1) as u32;
    }
    let h = st.alloc_obj(ObjKind::Generic, 16);
    if let Some(o) = st.obj_mut(h) {
        o.text = tag.to_string();
    }
    h
}

/// DAT セル型シングルトン: セルが 0 なら実体を確保してセルへ書く。
pub(crate) fn singleton_by_cell(st: &mut GameState, cell: u32, tag: &str) -> u32 {
    let cur: u32 = st.env.fix(cell);
    if cur != 0 {
        return cur;
    }
    let h = singleton_by_tag(st, tag);
    st.env.set_fix(cell, h);
    h
}

/// 正典: f3staging/f3blk_00400000_o2.cpp の NamedObj::FUN_00404eb0。
/// 現在名（FUN_00402a10 が返す name の複写）と比較し、異なれば name.Set(newName, 0)。
/// name は this+0x3c の BSStringT。状態レベルでは Object.text を名前の実体とする。
/// a0 は新名文字列へのポインタ: ハンドルのオブジェクトがあればその text、
/// 無ければ fix 空間の C 文字列として読む。
/// 未実行の呼出先: BSStringT::Set の内部割当（名前が変わる場合のみ text を差し替える）。
pub fn slot_00404eb0(this: usize, a0: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let new_name = if st.obj(a0 as u32).is_some() {
            st.obj(a0 as u32).map(|o| o.text.clone()).unwrap_or_default()
        } else {
            read_cstr_fix(st, a0 as u32)
        };
        if let Some(o) = st.obj_mut(h) {
            if o.text != new_name {
                o.text = new_name;
                o.set_u32(0x3c, a0 as u32);
            }
        }
    });
}

/// 正典: f3staging/f3blk_00420000_o2.cpp の FUN_00432f70。
/// DAT_010727b8 が既にあればそれを返し、無ければ new Singleton43 して返す
/// （正典はセルへの書戻しをせず、new の副作用でコンストラクタ側が保持する形だが、
/// 状態レベルでは確保したハンドルをセルへ記録する）。
/// 戻り値は背骨署名では破棄される。未実行の呼出先: Singleton43 のコンストラクタ本体。
pub fn slot_00432f70() {
    with_state(|st| {
        singleton_by_cell(st, 0x010727b8, "Singleton43@00432f70");
    });
}

/// 正典: f3staging/f3blk_00420000_o2.cpp の FUN_004340c0。
/// FUN_00585b40 → FUN_00593380 → FUN_005978a0 → FUN_004a3960 → FUN_004917c0 の
/// 順序呼出のみで構成され、直接の状態書込みは無い。
/// 未実行の呼出先: 上記5件全て（背骨・生成コードのいずれにも無い）。
pub fn slot_004340c0() {}

/// 正典: f3staging/f3blk_00420000_o2.cpp の Owner::FUN_00435fb0（現セル切替）。
/// cell が null か現セル（this+0x88）と同一なら何もしない。DAT_0106cc10 が
/// 立っていれば旧セルの後片付け呼出を行い、現セルを差し替え、新セルの
/// unkD0（+0xd0）通知、キー（+0x48）での FUN_00509c50、FUN_00434d40 を呼び、
/// this+0x24/0x28/0x2c/0x30/0x48/0x4c を 0x7fffffff にする。cell+0xe4 の指す先が
/// 非零なら DAT_0107a0d8 経由の検索呼出、零なら DAT_0107a0d8->unk64(+0x64)->unk1C
/// (+0x1c) を 0 にする。最後に DAT_01067b4c = !cell->FUN_00501170()。
/// 未実行の呼出先: FUN_00434d40 / FUN_00435070 / FUN_00433630 / FUN_00433420 /
/// FUN_004bfba0 / FUN_00509c50 / FUN_008257f0 / FUN_0061ab50 /
/// DAT_0107a0d8->FUN_004353f0 / Sub64::FUN_00434590 / Cell::FUN_00501170。
/// そのため DAT_01067b4c の書込み（00501170 の結果依存）は行わない。
pub fn slot_00435fb0(this: usize, a0: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        if a0 == 0 {
            return;
        }
        let cur = obj_u32(st, h, 0x88);
        if cur == a0 as u32 {
            return;
        }
        // DAT_0106cc10 が立つ場合の旧セル後片付けは全て未実行呼出のため状態変化なし。
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x88, a0 as u32);
        }
        let cell = a0 as u32;
        // cell+0xe4 の二重間接が零の経路: DAT_0107a0d8->+0x64 -> +0x1c = 0。
        let e4_ptr = obj_u32(st, cell, 0xe4);
        let e4_val: u32 = if e4_ptr != 0 { st.env.fix(e4_ptr) } else { 0 };
        if e4_val == 0 {
            let mgr: u32 = st.env.fix(0x0107a0d8);
            if mgr != 0 {
                let sub: u32 = st.env.fix(mgr.wrapping_add(0x64));
                if sub != 0 {
                    st.env.set_fix(sub.wrapping_add(0x1c), 0u32);
                }
            }
        }
        if let Some(o) = st.obj_mut(h) {
            for off in [0x24usize, 0x28, 0x2c, 0x30, 0x48, 0x4c] {
                o.set_u32(off, 0x7fff_ffff);
            }
        }
    });
}

/// 正典: f3staging/f3blk_00420000_o2.cpp の FUN_0043bbe0_ThisClass::FUN_0043bbe0。
/// this+0x00 の所有リストを FUN_007270f0（先頭）/ FUN_004c0140（次）で走査し、
/// 各要素を FUN_00c0050a（要素, 0, &DAT_00f4611c, &DAT_00f46b24, 0）で引いて、
/// 結果が非零かつ結果+0x34 のビット7が立てば要素の FUN_00554dc0(0) を呼ぶ。
/// 状態レベルでは children をリスト要素として走査する。
/// 未実行の呼出先: FUN_007270f0 / FUN_004c0140 / FUN_00c0050a / FUN_00554dc0
/// （検索結果に依存する分岐のため、状態書込みは発生しない）。
pub fn slot_0043bbe0(this: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let items: Vec<u32> = st.obj(h).map(|o| o.children.clone()).unwrap_or_default();
        for item in items {
            let _ = item; // FUN_00c0050a 未実行のため後段の判定・呼出は行わない。
        }
    });
}

/// 正典: f3staging/f3blk_00420000_o2.cpp の OwnerCd60::FUN_0043cd60。
/// items リスト（ListNodeCd60 の next 連鎖）を走査し、要素が null なら打ち切り、
/// 要素の FUN_00446f00() が真のものだけ FUN_00447220(arg) を呼ぶ。
/// 状態レベルでは children をリスト要素として走査する。
/// 未実行の呼出先: FUN_00446f00 / FUN_00447220（判定と本体が呼出先依存のため
/// 状態書込みは発生しない）。
pub fn slot_0043cd60(this: usize, a0: usize) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let items: Vec<u32> = st.obj(h).map(|o| o.children.clone()).unwrap_or_default();
        for item in items {
            if item == 0 {
                break;
            }
            let _ = a0; // FUN_00447220(arg) は未実行。
        }
    });
}

/// 正典: f3staging/f3blk_00440000_o2.cpp の FUN_0044f4b0。
/// 関数内 static な Singleton44f4b0 のアドレスを返すシングルトン取得。
/// 状態レベルではタグ付きオブジェクトを一度だけ確保して実体とする。
/// 戻り値は背骨署名では破棄される。未実行の呼出先: 無し（static 初期化のみ）。
pub fn slot_0044f4b0() {
    with_state(|st| {
        singleton_by_tag(st, "Singleton44f4b0@0044f4b0");
    });
}

/// 正典: f3staging/f3blk_00460000_o2.cpp の FUN_004766a0。
/// GetUserNameA(DAT_0106e5c0, &size=260) が成功したら、引数を FUN_00a29680
/// （"%s" 形式のログ出力）へ渡し、"Computer Name: %s" と整形した文字列も
/// 同じ出力へ渡す。状態レベルでは OS のユーザ名を DAT_0106e5c0 の
/// fix 空間バッファへ書く（260 バイト上限）。
/// 未実行の呼出先: FUN_00a29680（ログ出力×2）。
pub fn slot_004766a0(a0: usize) {
    let _ = a0; // 引数は未実行のログ呼出でのみ使われる。
    with_state(|st| {
        let user = std::env::var("USERNAME")
            .or_else(|_| std::env::var("USER"))
            .unwrap_or_default();
        if !user.is_empty() {
            write_cstr_fix(st, 0x0106e5c0, &user, 260);
        }
    });
}
