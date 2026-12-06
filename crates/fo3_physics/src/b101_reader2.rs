//! B101: メモリ内パックファイル処理・登録補助 (台帳 G031、VA 00a47c20〜00a486b0)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::HkArr;
use crate::b101_reader::{scan_fixups, SectionInfo};

/// VA 00a47c20: ヘッダ読み込みと各セクション読み込みのどちらかが 1 を返せば 1、
/// 全部成功すれば global fixup 適用 (VA 00a476e0) の結果で判定する。
pub fn load_packfile(
    read_header: &mut dyn FnMut() -> i32,
    section_count: i32,
    read_section: &mut dyn FnMut(i32) -> i32,
    apply_fixups: &mut dyn FnMut() -> i32,
) -> i32 {
    if read_header() != 0 || {
        let mut failed = false;
        for i in 0..section_count {
            if read_section(i) == 1 {
                failed = true;
                break;
            }
        }
        failed
    } {
        return 1;
    }
    if apply_fixups() == 1 {
        return 1;
    }
    0
}

/// VA 00a47ca0: マジック一致時のみ処理し、local fixup を書き換えて
/// セクションデータ表を埋め、最後に global fixup 適用結果を返す。
pub fn load_from_memory(
    magic_ok: bool,
    file_version: i32,
    sections: &[SectionInfo],
    section_data: &mut Vec<i32>,
    fix_section_offsets: &mut dyn FnMut(),
    apply_fixups: &mut dyn FnMut() -> i32,
) -> i32 {
    if magic_ok {
        if file_version < 4 {
            fix_section_offsets();
        }
        *section_data = vec![0; sections.len()];
        for (idx, s) in sections.iter().enumerate() {
            scan_fixups(&s.global_fixups, 0, &mut |_, _, _| {});
            section_data[idx] = s.base;
            let _ = idx;
        }
        // local fixup は 2 ワード走査 (scan_fixups の 3 ワード版とは別経路)
        return apply_fixups();
    }
    1
}

/// VA 00a47e60: 所有フラグが無ければバッファを解放シームへ渡し、
/// flags&1 なら本体をフリーリストへ戻すシームを呼ぶ。戻り値は this 相当の真値。
pub fn release_pair_array(
    capacity_and_flags: u32,
    data_len: i32,
    flags: u32,
    bucket_full: bool,
    free_buffer: &mut dyn FnMut(i32),
    push_free: &mut dyn FnMut(),
    spill: &mut dyn FnMut(),
) -> bool {
    if (capacity_and_flags & 0x8000_0000) == 0 {
        let capacity = (capacity_and_flags & 0x3fff_ffff) as i32;
        free_buffer(capacity * data_len);
    }
    if flags & 1 != 0 {
        if bucket_full {
            spill();
        } else {
            push_free();
        }
    }
    true
}

/// VA 00a47f80: 対象リストへ要素を追加する。
pub fn append_item(list: &mut Vec<i32>, item: i32) {
    list.push(item);
}

/// 三つ組 (名前, オブジェクト, 型) — VA 00a47fc0。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Triple12 {
    pub name: i32,
    pub object: i32,
    pub ty: i32,
}

/// VA 00a47fc0: 三つ組を配列末尾へ追加する (容量処理はモデル配列が担う)。
pub fn push_triple(arr: &mut HkArr<Triple12>, name: i32, object: i32, ty: i32) {
    if arr.size() == arr.capacity() {
        arr.grow_for(arr.size() + 1);
    }
    arr.data.push(Triple12 { name, object, ty });
}

/// VA 00a48010: 添字チェーンを辿って値を書き換え、関連リスト内の一致要素も
/// 置換し、最後に 2 つの通知シームを条件付きで呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn relink(
    chain: &mut [(i32, i32)],
    start: i32,
    related: &mut [i32],
    a1: i32,
    a2: i32,
    has_arg: bool,
    notify1: &mut dyn FnMut(i32),
    notify2: &mut dyn FnMut(i32),
    map_insert: &mut dyn FnMut(i32, i32),
) {
    let mut i = start;
    if a2 != 0 {
        map_insert(a2, i);
    }
    while i != -1 {
        let idx = i as usize;
        chain[idx].0 = a2;
        i = chain[idx].1;
    }
    for r in related.iter_mut() {
        if *r == a1 {
            *r = a2;
        }
    }
    notify1(a1);
    if has_arg {
        notify2(a2);
    }
}

/// VA 00a48200: 登録エントリを追加し、最終名/最終オブジェクトを記録する。
pub fn register_entry(
    entries: &mut Vec<(i32, i32, i32)>,
    last: &mut (i32, i32),
    name: i32,
    object: i32,
    ty: i32,
) {
    entries.push((name, object, ty));
    last.0 = name;
    last.1 = object;
}

/// VA 00a48260: チェーンを辿り各要素の値を second で置換する。
pub fn relink_chain(
    entries: &mut [(i32, i32)],
    start: i32,
    second: i32,
    has_second: bool,
    observe: &mut dyn FnMut(i32, i32),
) {
    if has_second {
        observe(second, start);
    }
    if start == -1 {
        return;
    }
    let mut index = start;
    loop {
        let idx = index as usize;
        entries[idx].0 = second;
        index = entries[idx].1;
        if index == -1 {
            break;
        }
    }
}

/// VA 00a483b0: holder が非空なら削除シームを呼ぶ。
pub fn delete_holder(holder: &mut Option<i32>, delete: &mut dyn FnMut(i32)) {
    if let Some(v) = holder.take() {
        delete(v);
    }
}

/// VA 00a483d0: 終端 0 の名前表の各要素と input の前方一致を調べる。
pub fn name_prefix_in_table(table: &[&str], input: &str) -> bool {
    for entry in table {
        if entry.is_empty() {
            break;
        }
        if input.len() >= entry.len() && &input[..entry.len()] == *entry {
            return true;
        }
    }
    false
}

/// VA 00a484b0: classversion 属性を読み、版数に応じて contentsversion を決める。
///  intern シームは文字列の実体化を表す。戻り値 0=成功, 1=範囲外。
pub fn parse_versions(
    class_version_text: Option<&str>,
    contents_version_text: Option<&str>,
    parse_int: &mut dyn FnMut(&str) -> i32,
    class_version: &mut i32,
    contents_version: &mut String,
) -> i32 {
    if let Some(text) = class_version_text {
        let version = parse_int(text);
        *class_version = version;
        if version != 1 {
            if !(2..=5).contains(&version) {
                return 1;
            }
            *contents_version = contents_version_text.unwrap_or("Havok-3.1.0").to_string();
            return 0;
        }
    }
    *contents_version = "Havok-3.0.0".to_string();
    0
}

/// VA 00a48530: 仮想呼び出しシームの結果をそのまま返す。
pub fn forward_virtual(arg: i32, vfn: &mut dyn FnMut(i32, i32) -> i32) -> i32 {
    vfn(arg, 0)
}

/// VA 00a48550: target 解決が 0 の場合だけ context 経由で対象を生成し、
/// 登録・後処理シームを順に呼ぶ。生成できなければ元の結果を返す。
#[allow(clippy::too_many_arguments)]
pub fn resolve_or_create(
    data: i32,
    a: i32,
    b: i32,
    c: i32,
    target_get: &mut dyn FnMut(i32) -> i32,
    ctx_handle: &mut dyn FnMut(i32) -> i32,
    ctx_flag: &mut dyn FnMut(i32) -> bool,
    ctx_create: &mut dyn FnMut(i32) -> i32,
    ctx_done: &mut dyn FnMut(i32),
    register: &mut dyn FnMut(i32),
    flag_dispose: &mut dyn FnMut(),
    flag_apply: &mut dyn FnMut(i32, i32),
    target_set: &mut dyn FnMut(i32),
) -> i32 {
    let mut result = target_get(data);
    if result == 0 {
        let handle = ctx_handle(data);
        if ctx_flag(handle) {
            result = ctx_create(handle);
            ctx_done(handle);
            register(result);
            flag_dispose();
            flag_apply(result, c);
            target_set(result);
            let _ = (a, b);
            return result;
        }
    }
    result
}

/// VA 00a485f0: 追跡済みならトップレベルを返し、そうでなければ finish 処理後に
/// 期待名とトップレベル名が一致する場合のみトップレベルを返す。
#[allow(clippy::too_many_arguments)]
pub fn finish_and_get_top(
    has_tracked: bool,
    top_level: i32,
    top_name: &str,
    expected: Option<&str>,
    loaded: &[i32],
    name_of: &mut dyn FnMut(i32) -> Option<String>,
    finish: &mut dyn FnMut(i32, &str) -> Option<i32>,
    track: &mut dyn FnMut(i32, i32),
    warn: &mut dyn FnMut(),
) -> Option<i32> {
    warn();
    if has_tracked {
        return Some(top_level);
    }
    for v in loaded {
        if let Some(class_name) = name_of(*v) {
            if let Some(info) = finish(*v, &class_name) {
                track(*v, info);
            }
        }
    }
    if let Some(exp) = expected {
        if exp != top_name {
            return None;
        }
    }
    Some(top_level)
}

/// VA 00a486b0: 共有マップ引きシームを 1 回呼ぶだけの関数。
pub fn shared_lookup(lookup: &mut dyn FnMut()) {
    lookup();
}
