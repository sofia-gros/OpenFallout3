//! b08b: 追加数再帰・現在セル切替・テクスチャ読み込み・エントリ取得系（4行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b08b.rs

use crate::reatk_b1_420000b::b01::{heap_context_enter, RefCounted};

#[cfg(test)]
#[path = "b08b_tests.rs"]
mod tests;

// ================= 0x00435200 =================

/// 木ノード（子列と判定結果・追加情報）。
#[derive(Clone, Debug, PartialEq)]
pub struct TreeNode {
    /// 子ノード id の列。
    pub children: Vec<u32>,
    /// コンテナ判定 callee の結果（仮想スロット 0x03）。
    pub is_container: bool,
    /// リーフ判定 callee の結果（仮想スロット 0x07）。
    pub is_leaf: bool,
    /// フラグバイト +0x30。
    pub flags30: u8,
    /// 追加情報の個数（extra が null の入力は原典では未定義動作）。
    pub extra_count: u16,
    /// 参照カウント。
    pub ref_count: i64,
    /// 仮想スロット 0x01 の呼び出し回数（DecRef で 0 のとき）。
    pub v01_calls: u32,
}

/// 追加情報の個数を再帰的に数える（0x00435200）。
///
/// トレース: ノードが null なら 0。各子についてローカル
/// スマートポインタが参照を保持し（反復終わりに DecRef）、
/// 子があれば: コンテナなら再帰した合計を足し、そうでなく
/// リーフなら、flag が真か子フラグのビット 0 が無い場合に
/// 追加個数を足す。
pub fn count_extra_recursive(nodes: &mut [TreeNode], node: u32, flag: bool) -> i32 {
    if node == 0 {
        return 0;
    }
    let mut total = 0i32;
    let children = nodes[(node - 1) as usize].children.clone();
    for child in children {
        if child != 0 {
            nodes[(child - 1) as usize].ref_count += 1;
        }
        if child != 0 {
            let (is_container, is_leaf, flags30, extra_count) = {
                let c = &nodes[(child - 1) as usize];
                (c.is_container, c.is_leaf, c.flags30, c.extra_count)
            };
            if is_container {
                total += count_extra_recursive(nodes, child, flag);
            } else if is_leaf && (flag || flags30 & 1 == 0) {
                total += extra_count as i32;
            }
        }
        if child != 0 {
            let c = &mut nodes[(child - 1) as usize];
            c.ref_count -= 1;
            if c.ref_count == 0 {
                c.v01_calls += 1;
            }
        }
    }
    total
}

// ================= 0x00435fb0 =================

/// 切替先セル。
#[derive(Clone, Debug, PartialEq)]
pub struct SwitchCell {
    /// セル id。
    pub id: u32,
    /// 追加情報 id +0xd0（0 が null）。
    pub extra: u32,
    /// キー +0x48。
    pub key48: i32,
    /// セル名（null か空なら名前なし）。
    pub name: Option<String>,
    /// チェック callee の結果。
    pub check_result: bool,
}

/// 現在セルの所有者状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchOwner {
    /// 現在セル id +0x88。
    pub current: u32,
    /// フィールド +0x34。
    pub field34: i32,
    /// リセットされる 6 フィールド（+0x24, +0x28, +0x2c, +0x30, +0x48, +0x4c）。
    pub fields: [i32; 6],
}

/// セル切替のシーム群。
pub trait CellSwitchSeams {
    /// 呼び出しシーム A（別行 0x00434d40）。
    fn call_a(&mut self);
    /// 一掃シーム（別行 0x00435070）。
    fn sweep(&mut self, a: i32, cell: u32) -> i32;
    /// 呼び出しシーム B（別行 0x00433630）。
    fn call_b(&mut self, a: i32) -> i32;
    /// 解放シーム（別行 0x00433420）。
    fn release(&mut self, a: i32);
    /// 追加情報シーム。
    fn extra_call(&mut self, extra: u32);
    /// キー設定シーム。
    fn set_key(&mut self, key: i32);
    /// 最新化シーム。
    fn refresh(&mut self);
    /// セル適用シーム。
    fn apply_cell(&mut self, cell: u32);
    /// テクスチャ読み込みシーム（別行 0x004353f0）。
    fn load_tex(&mut self, name: &str, a: i32, b: i32) -> u32;
    /// サブ割り当てシーム。
    fn sub_assign(&mut self, v: u32);
    /// サブ消去シーム。
    fn sub_clear(&mut self);
}

/// 現在セルを切り替える（0x00435fb0）。
///
/// トレース: セルが null か現在のセルと同じなら何もしない。
/// 大域フラグ A が立てば: フィールド +0x34 が非 0 なら呼び出し
/// A、一掃シーム (1, 現在セル) の件数を取り、+0x34 が 0 なら
/// 呼び出し B (1) の件数を加え、件数があれば解放シーム (0)。
/// 現在セルを差し替え、追加情報があれば追加シーム。新しい
/// セルのキーでキー設定シーム、呼び出し A、6 フィールドへ
/// 0x7fffffff を書き、最新化シーム、セル適用シーム。名前が
/// あり空でなければ TLS 文脈 0x1d のスコープ下でテクスチャ
/// 読み込みシーム (名前, 1, 1) の結果をサブ割り当てシームへ
/// 渡し（結果スマートポインタは破棄で DecRef）、無ければ
/// サブ消去シーム。最後に大域フラグ B へチェック結果の否定。
#[allow(clippy::too_many_arguments)]
pub fn set_current_cell(
    cell: Option<&SwitchCell>,
    owner: &mut SwitchOwner,
    global_flag_a: bool,
    global_flag_b: &mut bool,
    tls: &mut i32,
    objs: &mut [RefCounted],
    seams: &mut impl CellSwitchSeams,
) {
    let cell = match cell {
        Some(c) => c,
        None => return,
    };
    if owner.current == cell.id {
        return;
    }
    if global_flag_a {
        if owner.field34 != 0 {
            seams.call_a();
        }
        let mut count = seams.sweep(1, owner.current);
        if owner.field34 == 0 {
            count += seams.call_b(1);
        }
        if count != 0 {
            seams.release(0);
        }
    }
    owner.current = cell.id;
    if cell.extra != 0 {
        seams.extra_call(cell.extra);
    }
    seams.set_key(cell.key48);
    seams.call_a();
    owner.fields = [0x7fff_ffff; 6];
    seams.refresh();
    seams.apply_cell(cell.id);
    match &cell.name {
        Some(name) if !name.is_empty() => {
            let saved = heap_context_enter(tls, 0x1d);
            let result = seams.load_tex(name, 1, 1);
            seams.sub_assign(result);
            if result != 0 {
                let o = &mut objs[(result - 1) as usize];
                o.ref_count -= 1;
                if o.ref_count == 0 {
                    o.delete_this_calls += 1;
                }
            }
            *tls = saved;
        }
        _ => {
            seams.sub_clear();
        }
    }
    *global_flag_b = !cell.check_result;
}

// ================= 0x004353f0 =================

/// テクスチャ読み込みのシーム群。
pub trait TexSeams {
    /// キャッシュ引きシーム（out へ書き込む）。
    fn lookup_tex(&mut self, name: &str) -> u32;
    /// 存在確認シーム（アーカイブ種別つき）。
    fn exists_check(&mut self, name: &str, archive_type: u32) -> bool;
    /// 現在スレッド取得シーム。
    fn current_thread(&mut self) -> u32;
    /// 一時停止シーム。
    fn pause(&mut self);
    /// 再開シーム。
    fn resume(&mut self);
    /// 生成シーム（固定文字列の一時オブジェクトはこの内側）。
    fn create_tex(&mut self, name: &str) -> u32;
    /// 後処理シーム。
    fn post_load(&mut self, tex: u32);
    /// ログシーム（書式は大域文字列のため named seam）。
    fn log(&mut self, name: &str);
}

/// テクスチャを読み込む（0x004353f0）。
///
/// トレース: out へ 0 を代入し（旧値は DecRef）、キャッシュ
/// 引きシームの結果を out へ入れ、あればそのまま戻る。
/// archive_only ならアーカイブ種別 6。存在確認シームが偽で
/// quiet なら戻る。IO スレッドでなければ一時停止し、生成
/// シームの結果を out へ入れ（代入は旧値を DecRef）、paused
/// なら再開。out があれば後処理シーム、無くて quiet で
/// なければログシーム。
pub fn load_texture(
    name: &str,
    out: &mut u32,
    quiet: bool,
    archive_only: bool,
    io_thread: u32,
    objs: &mut [RefCounted],
    seams: &mut impl TexSeams,
) {
    fn assign(objs: &mut [RefCounted], slot: &mut u32, value: u32) {
        if *slot != 0 {
            let o = &mut objs[(*slot - 1) as usize];
            o.ref_count -= 1;
            if o.ref_count == 0 {
                o.delete_this_calls += 1;
            }
        }
        *slot = value;
    }
    assign(objs, out, 0);
    let found = seams.lookup_tex(name);
    *out = found;
    if *out != 0 {
        return;
    }
    let archive_type = if archive_only { 6 } else { 0 };
    if !seams.exists_check(name, archive_type) && quiet {
        return;
    }
    let paused = if seams.current_thread() != io_thread {
        seams.pause();
        true
    } else {
        false
    };
    let created = seams.create_tex(name);
    assign(objs, out, created);
    if paused {
        seams.resume();
    }
    if *out != 0 {
        seams.post_load(*out);
    } else if !quiet {
        seams.log(name);
    }
}

// ================= 0x0043bd10 =================

/// 255 件のエントリから添字で引く（0x0043bd10）。
///
/// トレース: 添字が 0 以上 0xfe 以下ならそのエントリ、
/// そうでなければ 0。
pub fn get_entry_255(entries: &[u32; 255], index: i32) -> u32 {
    if index >= 0 && (index as u32) <= 0xfe {
        entries[index as usize]
    } else {
        0
    }
}
