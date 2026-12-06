//! b05: 検索・状態処理・カウンタ解放・挿入・読み込み・保存サイズ・
//! 更新・リスト再構築系の下書き群（8行）。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000b/b05.rs

use crate::reatk_b1_420000b::b01::{heap_context_enter, RefCounted};
use crate::reatk_b1_420000b::chain::Chain;

#[cfg(test)]
#[path = "b05_tests.rs"]
mod tests;

// ================= 0x00432380 =================

/// 検索と値設定のシーム群。
pub trait LookupSeams {
    /// 文字変換シーム（1 バイト）。
    fn map_char(&mut self, c: u8) -> u8;
    /// スレッドデータ引きシーム。
    fn tls_lookup(&mut self) -> Option<u32>;
    /// スレッドデータ生成シーム。
    fn tls_create(&mut self) -> u32;
    /// 検索シーム（名前, キー）→ 値。
    fn lookup(&mut self, name: &str, key: &str) -> i32;
    /// 値設定シーム。
    fn set_value(&mut self, v: i32);
}

/// 名前を検索して値を設定する（0x00432380）。
///
/// トレース: 名前を変換シームで正規化し、スレッドデータを
/// （無ければ生成して）得て、検索シームへ (正規化名, 正規化名) の
/// 同じ文字列を 2 つ渡し、返った値を設定シームへ渡す。
pub fn lookup_and_set(name: &str, seams: &mut impl LookupSeams) {
    let mut lower = String::with_capacity(name.len());
    for &b in name.as_bytes() {
        lower.push(seams.map_char(b) as char);
    }
    let _data = match seams.tls_lookup() {
        Some(d) => d,
        None => seams.tls_create(),
    };
    let value = seams.lookup(&lower, &lower);
    seams.set_value(value);
}

// ================= 0x00436500 =================

/// 状態 5・6 の項目だけを処理する（0x00436500）。
///
/// トレース: 2 つの項目列をそれぞれ容量ぶん走査し、項目が非 null
/// で状態バイトが 5 か 6 のものだけ処理シームを呼ぶ（2,3,4 は
/// 読み飛ばし、それ以外は何もしない）。最後にリストシームを呼ぶ。
/// 本体の go フラグは最後まで真のまま変わらない。
pub fn process_state_items(
    items_a: &[u32],
    items_b: &[u32],
    cap_a: u32,
    cap_b: u32,
    states: &[u8],
    process: &mut impl FnMut(u32),
    list_call: &mut impl FnMut(),
) {
    for list in [(items_a, cap_a), (items_b, cap_b)] {
        let (items, cap) = list;
        let mut i = 0u32;
        while i < cap {
            let item = items[i as usize];
            if item != 0 {
                match states[(item - 1) as usize] {
                    2 | 3 | 4 => {}
                    5 | 6 => process(item),
                    _ => {}
                }
            }
            i += 1;
        }
    }
    list_call();
}

// ================= 0x00433420 =================

/// カウンタ解放のシーム群。
pub trait ReleaseSeams {
    /// 確認シーム。
    fn check(&mut self) -> u8;
    /// ロック設定シーム。
    fn lock_set(&mut self, v: i32);
    /// フラグ設定シーム。
    fn set_flag(&mut self, v: i32);
    /// リセットシーム。
    fn reset(&mut self);
    /// 比較交換シーム（ロック値へ exchange を書く）。
    fn compare_exchange(&mut self, lock: &mut i64, exchange: i64, comparand: i64);
}

/// カウンタつきロックを解放する（0x00433420）。
///
/// トレース: 大域フラグが非 0 で確認シームが 0 を返したら何も
/// しない。ロック設定シーム (0)、フラグ設定シーム (1) の順に呼び、
/// 所有者バイトか引数フラグが非 0 ならリセットシームを呼び、再度
/// フラグ設定シーム (1)。カウンタを 1 減らし、0 になったら比較
/// 交換シームへ (ロック, 0, 現在のロック値) を渡す。
pub fn release_counter_lock(
    global_flag: u8,
    owner_byte: u8,
    flag: u8,
    counter: &mut i32,
    lock: &mut i64,
    seams: &mut impl ReleaseSeams,
) {
    if global_flag != 0 && seams.check() == 0 {
        return;
    }
    seams.lock_set(0);
    seams.set_flag(1);
    if owner_byte != 0 || flag != 0 {
        seams.reset();
    }
    seams.set_flag(1);
    *counter -= 1;
    if *counter == 0 {
        let current = *lock;
        seams.compare_exchange(lock, 0, current);
    }
}

// ================= 0x00434ff0 =================

/// 項目挿入のシーム群。
pub trait InsertItemSeams {
    /// 最新化シーム（別行 0x004336d0）。
    fn refresh(&mut self);
    /// 追い出しシーム。
    fn evict(&mut self, item: u32);
}

/// 項目を押し出しながら挿入する（0x00434ff0）。
///
/// トレース: 先に最新化シーム。front は項目種別が 6 か 5 で真。
/// cutoff は格子サイズの二乗で、slots[cutoff-1] が空なら front は
/// 真になる。front でなく cutoff が容量未満なら index=cutoff から
/// 本体処理を先に実行し、そうでなければ index=0 から検査先行で
/// 回す。各段で previous を読み、displaced を書き、previous が
/// 挿入項目そのものなら即座に戻る。容量を使い切ったら、残った
/// displaced が非 null の場合に追い出しシームを呼び dirty を立てる。
/// cutoff が 0 になる入力（格子サイズ 0）は原典では範囲外参照の
/// 未定義動作のため対象外。
pub fn insert_item_displace(
    slots: &mut [u32],
    item: u32,
    item_kind: u8,
    grid_size: u32,
    capacity: u32,
    dirty: &mut bool,
    seams: &mut impl InsertItemSeams,
) {
    seams.refresh();
    let mut front = item_kind == 6 || item_kind == 5;
    let cutoff = grid_size.wrapping_mul(grid_size);
    if slots[(cutoff - 1) as usize] == 0 {
        front = true;
    }
    let mut displaced = item;
    let body_first = !front && cutoff < capacity;
    let mut index = if body_first { cutoff } else { 0 } as usize;
    let mut skip_check = body_first;
    loop {
        if !skip_check && index >= capacity as usize {
            break;
        }
        skip_check = false;
        let previous = slots[index];
        slots[index] = displaced;
        if previous == item {
            return;
        }
        displaced = previous;
        index += 1;
    }
    if displaced != 0 {
        seams.evict(displaced);
        *dirty = true;
    }
}

// ================= 0x00436980 =================

/// フラグつき項目読み込みのシーム群。
pub trait LoadFlagSeams {
    /// 項目チェックシーム。
    fn check(&mut self, item: u32) -> i32;
    /// パス取得シーム（項目, 1, 0）→ (パス, 対象 id)。
    fn get_path(&mut self, item: u32, a: i32, b: i32) -> (String, u32);
    /// 読み込みシーム（別行 0x004353f0 への呼び出し）。
    fn load(&mut self, path: &str);
    /// 項目への取り付けシーム。
    fn attach(&mut self, item: u32, obj: u32);
}

/// フラグつき項目を読み込む（0x00436980）。
///
/// トレース: ヒープ文脈 0x1d のガード下（早期 return でも復元）。
/// 大域フラグが立っていれば戻る。項目チェーンを辿り、末尾の空
/// ノードで打ち切る。各項目でチェックシームが真なら、パス取得
/// シーム (項目, 1, 0) で得たパスを読み込みシームへ渡し、取得した
/// 対象を取り付けシームへ渡す。対象を持つローカルスマート
/// ポインタは反復の終わりに DecRef される。
pub fn load_flagged_items(
    chain: &Chain,
    global_flag: bool,
    heap_ctx: &mut i32,
    objs: &mut [RefCounted],
    seams: &mut impl LoadFlagSeams,
) {
    let saved = heap_context_enter(heap_ctx, 0x1d);
    if !global_flag {
        let mut idx = 0usize;
        loop {
            if chain.is_terminal_empty(idx) || idx >= chain.items.len() {
                break;
            }
            let item = chain.items[idx];
            if item != 0 && seams.check(item) != 0 {
                let (path, obj) = seams.get_path(item, 1, 0);
                seams.load(&path);
                seams.attach(item, obj);
                if obj != 0 {
                    let o = &mut objs[(obj - 1) as usize];
                    o.ref_count -= 1;
                    if o.ref_count == 0 {
                        o.delete_this_calls += 1;
                    }
                }
            }
            idx += 1;
        }
    }
    *heap_ctx = saved;
}

// ================= 0x00436200 =================

/// デバッグ表示用のエントリ。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DbgEntry {
    /// フォーム id。
    pub id: u32,
    /// エントリ +5 から読むフラグ値。
    pub flags_at_5: u32,
}

/// 保存サイズ計算のシーム群。
pub trait SaveSizeSeams {
    /// 追加情報の有無シーム。
    fn has_extra(&mut self) -> bool;
    /// フォーム名取得シーム。
    fn form_name(&mut self, id: u32) -> String;
    /// 書式付きログ出力シーム（整形済み文字列を受け取る）。
    fn log(&mut self, msg: String);
}

/// 保存サイズを計算する（0x00436200）。
///
/// トレース: 追加情報シームが真なら 6 から始め、常に 4 を足す。
/// チェーン全ノードのうちデータが非 null の個数 ×6 を足し、
/// バージョンが 0x32 以上なら 4 を足す（いずれも 16 ビットの
/// 折り返し）。デバッグフラグが立ち現在エントリがあれば、整形
/// 済みログを出す（サイズは %-5i の左詰め、行番号は 0x1818、
/// ファイル名は固定文字列）。
pub fn compute_save_size(
    chain: &Chain,
    version: u8,
    debug_flag: bool,
    current: Option<&DbgEntry>,
    seams: &mut impl SaveSizeSeams,
) -> u16 {
    let mut size: u16 = if seams.has_extra() { 6 } else { 0 };
    size = size.wrapping_add(4);
    let mut count = 0u32;
    for &data in &chain.items {
        if data != 0 {
            count += 1;
        }
    }
    size = size.wrapping_add((count as u16).wrapping_mul(6));
    if version >= 0x32 {
        size = size.wrapping_add(4);
    }
    if debug_flag {
        if let Some(e) = current {
            let name = seams.form_name(e.id);
            seams.log(format!(
                "GetSaveSize(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\TES.cpp",
                size, e.id, name, e.flags_at_5, 0x1818
            ));
        }
    }
    size
}

// ================= 0x0043cd30 =================

/// リスト項目を全て更新する（0x0043cd30）。
///
/// トレース: 先頭ノードから、ノードがあり項目が非 null の間
/// 項目の更新シームを呼ぶ（項目が null のノードで止まる）。
/// 終わったら仕上げシームを呼ぶ。
pub fn update_list_items(
    chain: &Chain,
    update: &mut impl FnMut(u32),
    finish: &mut impl FnMut(),
) {
    let mut idx = 0usize;
    while idx < chain.items.len() {
        let item = chain.items[idx];
        if item == 0 {
            break;
        }
        update(item);
        idx += 1;
    }
    finish();
}

// ================= 0x0042bbb0 =================

/// リンクノード（next と ref が共用体で同じ領域）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LinkNode2 {
    /// リンク値（next 兼 ref）。
    pub link: u32,
}

/// 再構築の元データ。
#[derive(Clone, Debug, PartialEq)]
pub struct RebuildSource {
    /// 元の個数（作業個数はこの 2 倍）。
    pub count: u32,
    /// エントリ列（ノード id）。
    pub entries: Vec<u32>,
}

/// 再構築対象の所有者。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RebuildOwner {
    /// 先頭ノード id。
    pub head: u32,
    /// 個数。
    pub count: u32,
}

/// リストをエントリにあるものだけへ再構築する（0x0042bbb0）。
///
/// トレース: ヒープ文脈 6 のガード下。作業個数 n は元個数の 2 倍。
/// エントリ列をコピーし（モデルでは Vec の複製）、旧リストを
/// 先頭から外しながら各ノードをエントリ列で線形検索する。
/// 見つからなければノードのリンクを 0 にして破棄シームで消し、
/// 見つかれば新リストの先頭へつなぎ個数を数える（結果として
/// 残ったノードは逆順になる）。最後に head と count を書き換える。
/// ノード破棄時のデストラクタは、リンクを 0 にしたことで共用体の
/// ref も null になるため Release は呼ばれない。
pub fn rebuild_list(
    owner: &mut RebuildOwner,
    nodes: &mut [LinkNode2],
    source: &RebuildSource,
    heap_ctx: &mut i32,
    delete_node: &mut impl FnMut(u32),
) {
    let saved = heap_context_enter(heap_ctx, 6);
    let n = source.count.wrapping_mul(2) as usize;
    let entries: Vec<u32> = source.entries.clone();
    let mut new_head = 0u32;
    let mut new_count = 0u32;
    while owner.head != 0 {
        let node = owner.head;
        owner.head = nodes[(node - 1) as usize].link;
        let mut found = false;
        for i in 0..n {
            if entries[i] == node {
                found = true;
                break;
            }
        }
        if !found {
            nodes[(node - 1) as usize].link = 0;
            delete_node(node);
            continue;
        }
        nodes[(node - 1) as usize].link = new_head;
        new_count += 1;
        new_head = node;
    }
    owner.head = new_head;
    owner.count = new_count;
    *heap_ctx = saved;
}
