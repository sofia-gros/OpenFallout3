//! 正典準拠の実装バッチ2 後半（007f9140 以降の init 系スロット）。
//! 規範は batch2.rs と同じ: 未実行の呼出先は各関数の doc に明記する。

use std::sync::Mutex;

use crate::state::{with_state, GameState, ObjKind};

use super::{fix_bytes, fix_write_str, singleton};

/// 007f9140 の static 実体の保持セル。
static S_7F9140: Mutex<u32> = Mutex::new(0);
/// 007f92a0 の static 実体の保持セル。
static S_7F92A0: Mutex<u32> = Mutex::new(0);
/// 00bccee0 の static 実体の保持セル。
static S_BCCEE0: Mutex<u32> = Mutex::new(0);
/// 00bce1f0 の static 実体の保持セル。
static S_BCE1F0: Mutex<u32> = Mutex::new(0);
/// 00ab5c60 の g_initializedAL_ab5 の状態レベル保持セル。
static S_AB5_INIT: Mutex<bool> = Mutex::new(false);

/// 正典: f3staging/f3blk_007e0000_o2.cpp の FUN_007f9140。
/// function-local static な FUN_007f9310{unk00, unk04}（8 バイト）の
/// アドレスを返す。背骨の署名は戻り値なしのため、状態レベルでは
/// 実体の生成と保持のみを行う。未実行: FUN_007f9310 の ctor/dtor。
pub fn slot_007f9140() {
    let _ = singleton(&S_7F9140, 8);
}

/// 正典: f3staging/f3blk_007e0000_o2.cpp の FUN_007f92a0。
/// function-local static な FUN_007f9370 のアドレスを返す。背骨の
/// 署名は戻り値なしのため、状態レベルでは実体の生成と保持のみを
/// 行う。未実行: FUN_007f9370 の ctor と dtor が呼ぶ FUN_007f9360。
pub fn slot_007f92a0() {
    let _ = singleton(&S_7F92A0, 8);
}

/// 正典: staging/blk_00a60000_o2.cpp の FUN_00829290。
/// TLS フィールド（g_tls+0x298）を 15 にしてヒープ（DAT_01090a78 の
/// FUN_0086b930）から Table（data 0xfa4 バイト + count、計 0xfa8）を
/// 確保し memset 0・count=0 として DAT_0108f068 へ、続いて
/// EntryBlock（count + Entry 0xb28 バイト×7、計 0x4e1c）を確保し
/// count=7・各 Entry を FUN_00828d50 で構築して DAT_0108f064 へ
/// entries 先頭を格納し、TLS を復元して DAT_0108f061 = false とする。
/// 未実行の呼出先: FUN_0086b930（状態レベルではゼロ初期化オブジェ
/// クトの生成で置き換え）、FUN_00c00610（memset）、FUN_00401020 と
/// FUN_00828d50（Entry 構築）、TLS フィールドの保存／設定／復元。
/// 確保失敗分岐はオブジェクト生成が常に成功するため辿らない。
pub fn slot_00829290() {
    with_state(|st| {
        let table = st.alloc_obj(ObjKind::Generic, 0xfa8);
        st.env.set_fix(0x0108f068, table);
        let block = st.alloc_obj(ObjKind::Generic, 0x4e1c);
        if let Some(o) = st.obj_mut(block) {
            o.set_u32(0, 7);
        }
        // 正典は block+4（entries 先頭）を格納する。ハンドル模型では
        // block 本体のハンドルを格納し、+4 の差は doc に留める。
        st.env.set_fix(0x0108f064, block);
        st.env.set_fix(0x0108f061, 0u8);
    });
}

/// 正典: staging/blk_00aa0000_o2.cpp の FUN_00aa20b0（VA 0x0089f850、
/// canon-index の対応付けによる。引数 value は a0）。
/// TLS 状態（unk2b4）を 15 に保存・設定し、DAT_011f6118 の既存値を
/// 優先しつつ対象を決め（value が 0 で既存も無ければ 8 バイト確保
/// して FUN_00aa2200 で構築し DAT_011f610d=1、それ以外は 0）、
/// DAT_011f6118 へ格納、InitSystemCall::FUN_00aa3050 と
/// DAT_011f6110 のコールバック、DAT_011f60c8 のコールバック配列
/// （個数は DAT_011f6108）を順に呼び、TLS を復元して
/// DAT_011f610c = 1 とする。未実行の呼出先: FUN_00aa3050、
/// DAT_011f6110 と DAT_011f60c8[] の関数ポインタ呼出、TLS の
/// 保存／設定／復元、FUN_00aa3e40（確保。状態レベルではオブジェ
/// クト生成で置き換え）と FUN_00aa2200（構築）。
pub fn slot_0089f850(a0: usize) {
    with_state(|st| {
        let existing: u32 = st.env.fix(0x011f6118);
        let mut value = a0 as u32;
        let flag: u8 = if value == 0 {
            if existing == 0 {
                value = st.alloc_obj(ObjKind::Generic, 8);
                1
            } else {
                value = existing;
                0
            }
        } else {
            if existing != 0 {
                value = existing;
            }
            0
        };
        st.env.set_fix(0x011f610d, flag);
        st.env.set_fix(0x011f6118, value);
        let _cb: u32 = st.env.fix(0x011f6110);
        let n: u32 = st.env.fix(0x011f6108);
        for i in 0..n {
            let _cb_i: u32 = st.env.fix(0x011f60c8 + i * 4);
        }
        st.env.set_fix(0x011f610c, 1u8);
    });
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の Loader::FUN_00aa4b30
/// （int state は a0）。this のレイアウト: unk18 +0x18、counts30
/// +0x30、source3c +0x3c、state40 +0x40、pending44 +0x44、
/// progress50 +0x50。state40 == 7 なら即戻る。DAT_01066430 = false
/// とし、unk18 == 0 かつ source の件数 0 かつ pending44 の戻り 0
/// なら state40 = 6、DAT_01066430 = true で戻る。それ以外は
/// state40 = state、FUN_00aa42d0(state, 0)、Pending(state) を
/// total として進捗ループ（progress50 へ百分率、waiting > 件数
/// なら Sleep(50)、FUN_00aa49c0 で done 判定、left = Pending）を
/// 回し、state40 = 6、progress50(100)、DAT_01066430 = true とする。
/// Pending(type) = pending44() + Σ counts30[0..=type*4+3] +
/// source->GetCount()。未実行の呼出先: GetCount / pending44 /
/// progress50（いずれも結果 0 として扱う）、FUN_00aa42d0、
/// FUN_00aa49c0（未実行のため反復は 1 回で done とみなす）、
/// Sleep(50)。counts30 の合計と state40 / DAT_01066430 の書込は
/// 正典通りに行う。
pub fn slot_00aa4b30(this: usize, a0: i32) {
    with_state(|st| {
        let h = GameState::handle_of(this);
        let (unk18, counts) = match st.obj(h) {
            Some(o) => {
                if o.u32_at(0x40) as i32 == 7 {
                    return;
                }
                (o.u32_at(0x18), o.u32_at(0x30))
            }
            None => return,
        };
        st.env.set_fix(0x01066430, 0u8);
        // GetCount() と pending44() は未実行のため 0。
        let pending = |st: &GameState, ty: i32| -> u32 {
            if counts == 0 {
                return 0;
            }
            let lim = (ty * 4 + 3).max(0) as u32;
            (0..=lim).map(|i| st.env.fix::<u32>(counts + i * 4)).sum()
        };
        if unk18 == 0 {
            if let Some(o) = st.obj_mut(h) {
                o.set_u32(0x40, 6);
            }
            st.env.set_fix(0x01066430, 1u8);
            return;
        }
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x40, a0 as u32);
        }
        let _total = pending(st, a0);
        let _left = _total;
        // 進捗ループ本体（progress50 / Sleep / FUN_00aa49c0）は未実行。
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(0x40, 6);
        }
        st.env.set_fix(0x01066430, 1u8);
    });
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の FUN_00aa5d90（const char*）。
/// DAT_01269f88（容量 260）へ DAT_0116d880 の文字列を strcpy_s し、
/// a0 の文字列を strcat_s する。DAT_0116d880 は実行時に埋まる
/// バッファであり、fix 空間から読む。
pub fn slot_00aa5d90(a0: usize) {
    with_state(|st| {
        let mut s = fix_bytes(&st.env, 0x0116d880, 259);
        if a0 != 0 {
            s.extend_from_slice(&fix_bytes(&st.env, a0 as u32, 259));
        }
        fix_write_str(&mut st.env, 0x01269f88, &s, 260);
    });
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の FUN_00aa5dc0（void*）。
/// FUN_00c007fc(&DAT_0116d498, 0x104, &DAT_0116d880) で基準文字列を
/// バッファ（DAT_0116d498 のアドレス自体が先頭）へコピーし、続いて
/// FUN_00c00fcc(&DAT_0116d498, 0x104, param_1) で a0 の文字列へ
/// 置き換える。未実行の呼出先: FUN_00c007fc / FUN_00c00fcc の実体
/// （状態レベルでは strcpy_s 相当の書込として行う）。a0 が 0 の
/// 場合は 2 回目のコピーを行わず基準文字列が残る。
pub fn slot_00aa5dc0(a0: usize) {
    with_state(|st| {
        let base = fix_bytes(&st.env, 0x0116d880, 0x103);
        fix_write_str(&mut st.env, 0x0116d498, &base, 0x104);
        if a0 != 0 {
            let s = fix_bytes(&st.env, a0 as u32, 0x103);
            fix_write_str(&mut st.env, 0x0116d498, &s, 0x104);
        }
    });
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の FUN_00aa5df0（const char*）。
/// g_01269fe8（容量 0x104）へ FUN_00ec65a6 で DAT_0116d880 の文字列
/// を書き、_strcat_s で a0 の文字列を連結する。未実行の呼出先:
/// FUN_00ec65a6 の実体（書式なし文字列として扱い、状態レベルでは
/// そのままコピーする）と _strcat_s の実体（連結書込で置き換え）。
pub fn slot_00aa5df0(a0: usize) {
    with_state(|st| {
        let mut s = fix_bytes(&st.env, 0x0116d880, 0x103);
        if a0 != 0 {
            s.extend_from_slice(&fix_bytes(&st.env, a0 as u32, 0x103));
        }
        fix_write_str(&mut st.env, 0x01269fe8, &s, 0x104);
    });
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の FUN_00aa5e20（const char*）。
/// DAT_0116d288（容量 260）へ DAT_0116d880 の文字列を strcpy_s し、
/// a0 の文字列を strcat_s して、その戻り値を返す。strcat_s の
/// 規約通り、収まれば 0、溢れれば宛先を空にして ERANGE(34) を返す。
pub fn slot_00aa5e20(a0: usize) -> i32 {
    with_state(|st| {
        let mut s = fix_bytes(&st.env, 0x0116d880, 259);
        if a0 != 0 {
            s.extend_from_slice(&fix_bytes(&st.env, a0 as u32, 259));
        }
        if s.len() > 259 {
            st.env.set_fix(0x0116d288, 0u8);
            return 34;
        }
        fix_write_str(&mut st.env, 0x0116d288, &s, 260);
        0
    })
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の FUN_00aa65e0。
/// NiStream::FUN_0082b9e0（ローダ登録）へ、名前文字列（DAT の
/// アドレス）とローダ関数の組を 25 件、正典の順序で登録する:
/// 0x00e89c04→0x00ab9bf0, 0x00e89bf0→0x00ab9e50, 0x00e89bd8→0x00aafc50,
/// 0x00e89bd0→0x00ab0e80, 0x00e89a54→0x00aa6080, 0x00e89bb0→0x00ab9ab0,
/// 0x00e89ba0→0x00aaa860, 0x00e89b84→0x00ab8ff0, 0x00e89b70→0x00ab08a0,
/// 0x00e89b5c→0x00ab8590, 0x00e89b50→0x00ab7ca0, 0x00e89b40→0x00aab240,
/// 0x00e89b34→0x00aaaf70, 0x00e89b28→0x00aa7020, 0x00e89b08→0x00ab50a0,
/// 0x00e89af0→0x00ab7ac0, 0x00e89450→0x00a9f370, 0x00e89adc→0x00aaa2c0,
/// 0x00e89488→0x00aa0c00, 0x00e89460→0x00a9f530, 0x00e89ac8→0x00ab6be0,
/// 0x00e89ab4→0x00aad720, 0x00e89a98→0x00ab64f0, 0x00e89a88→0x00aab0e0,
/// 0x00e89a6c→0x00ab5f10。未実行の呼出先: FUN_0082b9e0 本体
/// （NiStream の内部レジストリは実状態に無いため、登録は状態
/// レベルでは本ファイルの保持列へ記録するに留める）。
pub fn slot_00aa65e0() {
    /// 登録表の状態レベル保持列（名前 DAT アドレス, ローダ VA）。
    static REGISTRY: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
    const PAIRS: [(u32, u32); 25] = [
        (0x00e89c04, 0x00ab9bf0), (0x00e89bf0, 0x00ab9e50), (0x00e89bd8, 0x00aafc50),
        (0x00e89bd0, 0x00ab0e80), (0x00e89a54, 0x00aa6080), (0x00e89bb0, 0x00ab9ab0),
        (0x00e89ba0, 0x00aaa860), (0x00e89b84, 0x00ab8ff0), (0x00e89b70, 0x00ab08a0),
        (0x00e89b5c, 0x00ab8590), (0x00e89b50, 0x00ab7ca0), (0x00e89b40, 0x00aab240),
        (0x00e89b34, 0x00aaaf70), (0x00e89b28, 0x00aa7020), (0x00e89b08, 0x00ab50a0),
        (0x00e89af0, 0x00ab7ac0), (0x00e89450, 0x00a9f370), (0x00e89adc, 0x00aaa2c0),
        (0x00e89488, 0x00aa0c00), (0x00e89460, 0x00a9f530), (0x00e89ac8, 0x00ab6be0),
        (0x00e89ab4, 0x00aad720), (0x00e89a98, 0x00ab64f0), (0x00e89a88, 0x00aab0e0),
        (0x00e89a6c, 0x00ab5f10),
    ];
    let mut reg = REGISTRY.lock().unwrap();
    for p in PAIRS {
        reg.push(p);
    }
}

/// 正典: f3staging/f3blk_00aa0000_o2.cpp の FUN_00ab5c60。
/// g_initializedAL_ab5 が偽のときだけ FUN_00aba530 / FUN_00ab0d80 /
/// FUN_00ab01f0 / FUN_00ab7e40 / FUN_00aba030 / FUN_00ab7b90 /
/// FUN_00aa5f20 を順に呼び、フラグを真にする。各呼出先は背骨
/// スロットに無く、生成テーブルにあれば exec_generated で実行する
/// （無いものは未実行）。g_initializedAL_ab5 は VA が正典本文から
/// 特定できないため状態レベル保持セルで管理する。
pub fn slot_00ab5c60() {
    let mut done = S_AB5_INIT.lock().unwrap();
    if *done {
        return;
    }
    with_state(|st| {
        for va in [
            0x00aba530u32, 0x00ab0d80, 0x00ab01f0, 0x00ab7e40, 0x00aba030, 0x00ab7b90,
            0x00aa5f20,
        ] {
            let _ = crate::gentable::exec_generated(va, &mut st.env);
        }
    });
    *done = true;
}

/// 正典: bsshader/bsshadersdm.cpp の BSShaderInitializer::
/// InitializeMultiBounds（VA 0x00b458d0、canon-index の対応付け）。
/// DAT_01201f70 が偽なら BSFadeNode::InitializeMultiBounds と
/// BSShaderRenderUtility::InitializeMultiBounds を呼び、真にする。
/// 未実行の呼出先: 上記 2 件（NiAlphaProperty やテクスチャ名
/// オブジェクトの生成を伴い、実状態に対応物が無いため）。
pub fn slot_00b458d0() {
    with_state(|st| {
        if !st.env.fix::<bool>(0x01201f70) {
            st.env.set_fix(0x01201f70, 1u8);
        }
    });
}

/// 正典: f3staging/f3blk_00bc0000_o2.cpp の Array::FUN_00bc7cc0
/// （const char* path は a0）。path が非 null なら、末尾が '\\' で
/// なければ '\\' を補った複写をヒープ（DAT_01090a78 の FUN_0086b930）
/// から確保して Append する。未実行の呼出先: FUN_0086b930（状態
/// レベルでは Env の文字列確保で置き換え）と Append の内部配列
/// 操作（状態レベルでは this の children への追加で置き換え）。
/// 空文字列は正典では path[len-1] の範囲外読取（未定義）のため、
/// 末尾なしとして '\\' を補う側に倒す。
pub fn slot_00bc7cc0(this: usize, a0: usize) {
    if a0 == 0 {
        return;
    }
    with_state(|st| {
        let mut s = fix_bytes(&st.env, a0 as u32, 0x10000);
        if s.last() != Some(&0x5c) {
            s.push(0x5c);
        }
        let copy = st.env.lit_str(&s);
        let h = GameState::handle_of(this);
        if let Some(o) = st.obj_mut(h) {
            o.children.push(copy);
        }
    });
}

/// 正典: f3staging/f3blk_00bc0000_o2.cpp の FUN_00bc8140 の ctor
/// （int, int, bool flag。a0 / a1 は正典でも無名で未使用）。
/// DAT_011785d0 が空なら this を格納し、FUN_0089f340(FUN_00bc8120)
/// と FUN_0089f220(FUN_00bc7f00) でコールバックを登録し、
/// DAT_011785d4 = flag とする。State{a,b,c} は vtable の直後
/// （this+8）でゼロ初期化される。未実行の呼出先: FUN_0089f340 /
/// FUN_0089f220（コールバック登録そのもの）。
pub fn slot_00bc8140(this: usize, _a0: i32, _a1: i32, a2: bool) {
    with_state(|st| {
        let cur: u32 = st.env.fix(0x011785d0);
        if cur == 0 {
            st.env.set_fix(0x011785d0, this as u32);
        }
        st.env.set_fix(0x011785d4, a2 as u8);
        let h = GameState::handle_of(this);
        if let Some(o) = st.obj_mut(h) {
            o.set_u32(8, 0);
            o.set_u32(12, 0);
            o.set_u32(16, 0);
        }
    });
}

/// 正典: f3staging/f3blk_00bc0000_o2.cpp の FUN_00bccee0。
/// function-local static な FUN_00bcec80 のアドレスを返す。背骨の
/// 署名は戻り値なしのため、状態レベルでは実体の生成と保持のみを
/// 行う。未実行: FUN_00bcec80 の ctor と dtor が呼ぶ FUN_00bceca0。
pub fn slot_00bccee0() {
    let _ = singleton(&S_BCCEE0, 8);
}

/// 正典: f3staging/f3blk_00bc0000_o2.cpp の FUN_00bce1f0。
/// function-local static な BSTaskletManager(6) のアドレスを返す
/// （vtable +0、unk04 +4 のため 8 バイトで保持する）。
/// 未実行: BSTaskletManager の ctor（引数 6）と dtor。
pub fn slot_00bce1f0() -> usize {
    singleton(&S_BCE1F0, 8) as usize
}

/// 正典: f3staging/f3blk_00be0000_o2.cpp の FUN_00bfc3f0。
/// DAT_01179800 へ new NameHolder("Tileptr") を格納する。文字列は
/// 正典本文のリテラル。未実行: NameHolder の ctor のうち名前の
/// 保持以外（状態レベルでは Object の text へ名前を保持する）。
pub fn slot_00bfc3f0() {
    with_state(|st| {
        let h = st.alloc_obj(ObjKind::Generic, 8);
        if let Some(o) = st.obj_mut(h) {
            o.text = "Tileptr".to_string();
        }
        st.env.set_fix(0x01179800, h);
    });
}

/// 正典: f3twins/f005_0.cpp の FUN_00c24b70。本体は空（1 バイトの
/// ret のみ）であり、正典通りに何もしない。
pub fn slot_00c24b70() {}
