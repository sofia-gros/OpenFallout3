//! B101: レジストリ構築・追跡オブジェクト生成 (台帳 G031、VA 00a46950〜00a476e0)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::HkArr;

/// セクションの fixup 情報モデル。
#[derive(Clone, Debug, Default)]
pub struct SectionInfo {
    pub base: i32,
    pub global_fixups: Vec<i32>,
    pub global_bytes: i32,
    pub virtual_fixups: Vec<i32>,
    pub virtual_bytes: i32,
}

/// fixup ワード列を 3 ワードずつ走査する共通手順 (source==-1 は読み飛ばす)。
pub fn scan_fixups(words: &[i32], bytes: i32, visit: &mut dyn FnMut(i32, i32, i32)) {
    let mut i = 0;
    while i < (bytes / 4) as usize {
        let src = words[i];
        if src != -1 {
            visit(src, words[i + 1], words[i + 2]);
        }
        i += 3;
    }
}

/// VA 00a476e0 (前半): 全セクションの global fixup を解決しポインタスロットへ書く。
pub fn apply_global_fixups(
    sections: &[SectionInfo],
    slots: &mut Vec<(i32, i32)>,
    get_class: &mut dyn FnMut(i32, i32) -> i32,
) {
    for s in sections {
        scan_fixups(&s.global_fixups, s.global_bytes, &mut |src, tsec, toff| {
            let value = get_class(tsec, toff);
            slots.push((s.base + src, value));
        });
    }
}

/// VA 00a47470 (本体): 追跡オブジェクトを初回だけ構築し、global fixup は
/// AddReference、virtual fixup は AddObject として登録する。
/// 旧版時の後段処理はシーム old_version_pass に分離した。
#[allow(clippy::too_many_arguments)]
pub fn build_tracked(
    tracked_exists: bool,
    file_version: i32,
    sections: &[SectionInfo],
    resolve: &mut dyn FnMut(i32, i32) -> i32,
    add_reference: &mut dyn FnMut(i32, i32),
    add_object: &mut dyn FnMut(i32, i32),
    set_top_level: &mut dyn FnMut(),
    old_version_pass: &mut dyn FnMut(),
) -> bool {
    if tracked_exists {
        return true;
    }
    let is_old = file_version == 1;
    for (idx, s) in sections.iter().enumerate() {
        if !is_old {
            scan_fixups(&s.global_fixups, s.global_bytes, &mut |src, tsec, toff| {
                let target = resolve(tsec, toff);
                add_reference(target, s.base + src);
            });
        }
        scan_fixups(&s.virtual_fixups, s.virtual_bytes, &mut |src, tsec, toff| {
            let obj = resolve(idx as i32, src);
            let _name = resolve(tsec, toff);
            add_object(obj, _name);
        });
    }
    set_top_level();
    if is_old {
        old_version_pass();
    }
    true
}

/// VA 00a47170: 既に読み込み済み (シーム判定) なら 1、そうでなければ読み込み結果。
pub fn load_if_needed(
    already: &mut dyn FnMut(i32) -> bool,
    offset: i32,
    load: &mut dyn FnMut() -> i32,
) -> i32 {
    if !already(offset) {
        return load();
    }
    1
}

/// VA 00a471c0: imports は add 系、exports は remove 系へ流し、local fixup 個数を
/// table_probe (VA 00a45ec0) で数えて 3 ワードずつディスパッチする。
pub fn unload_section(
    imports: &[i32],
    exports: &[i32],
    data: &[i32],
    span: i32,
    add_cb: &mut dyn FnMut(i32),
    remove_cb: &mut dyn FnMut(i32),
    dispatch: &mut dyn FnMut(i32),
    remove_base: &mut dyn FnMut(),
) -> i32 {
    for v in imports {
        add_cb(*v);
    }
    for v in exports {
        remove_cb(*v);
    }
    let count = crate::b101_sweep::table_probe(span, 3, data);
    let mut i = 0;
    while i < count {
        dispatch(data[i as usize]);
        i += 3;
    }
    remove_base();
    0
}

/// VA 00a46950 (骨格): クラス一覧が空なら fixup 収集シームで埋め、
/// レジストリを生成して各クラスと静的クラス表を登録する。
/// 静的クラス表の実体はシーム値 (アドレス定数はバイナリ側) で受ける。
pub fn build_registry(
    classes: &mut Vec<i32>,
    collect: &mut dyn FnMut(&mut Vec<i32>),
    make_registry: &mut dyn FnMut() -> i32,
    register: &mut dyn FnMut(i32, i32),
    static_classes: &[i32],
    alt_static: &[i32],
    use_alt: bool,
) -> i32 {
    if classes.is_empty() {
        collect(classes);
    }
    let result = make_registry();
    if !classes.is_empty() {
        for c in classes.clone() {
            register(result, c);
        }
        let list: &[i32] = if use_alt { alt_static } else { static_classes };
        for c in list {
            register(result, *c);
        }
        return result;
    }
    result
}

/// VA 00a46b50 (骨格): キャッシュが無ければレジストリ構築と fixup 走査を行い、
/// 必要容量 (2 倍ルール) を確保してからルート型で読み込みを開始する。
/// 各下位処理はシーム。戻り値はキャッシュ済みフラグ。
#[allow(clippy::too_many_arguments)]
pub fn get_or_build_cache(
    cached: bool,
    capacity: i32,
    needed_flags: i32,
    build: &mut dyn FnMut(),
    reserve: &mut dyn FnMut(i32),
    load_root: &mut dyn FnMut(),
) -> bool {
    if !cached {
        build();
        let needed_raw = needed_flags & 0x7fff_ffff;
        let mut needed = needed_raw;
        if capacity < needed {
            let doubled = capacity * 2;
            if needed < doubled {
                needed = doubled;
            }
            reserve(needed);
        }
        load_root();
    }
    true
}

/// VA 00a46f50: セクション読み込み。読めたら local fixup をポインタへ書き換え、
/// exports/imports を登録し、名前セクションならオフセットを相対化する。
#[allow(clippy::too_many_arguments)]
pub fn read_section(
    data: &mut Vec<i32>,
    bytes_ok: bool,
    local_fixups: &[i32],
    local_bytes: i32,
    exports: &[(i32, i32)],
    imports: &[(i32, i32)],
    add_export: &mut dyn FnMut(i32, i32),
    add_import: &mut dyn FnMut(i32, i32),
    is_name_section: bool,
    name_offset: i32,
    file_version: i32,
    resolve_name_pos: &mut dyn FnMut() -> i32,
    header_name_offset: &mut i32,
) -> i32 {
    if bytes_ok {
        let mut i = 0;
        while i < local_bytes / 4 {
            let src = local_fixups[i as usize];
            if src != -1 {
                let dst = local_fixups[(i + 1) as usize];
                if (src as usize) < data.len() {
                    data[src as usize] = dst;
                }
            }
            i += 2;
        }
        for (n, d) in exports {
            add_export(*n, *d);
        }
        for (n, l) in imports {
            add_import(*n, *l);
        }
        if is_name_section && name_offset >= 0 && file_version < 3 {
            let name_pos = resolve_name_pos();
            *header_name_offset = name_pos;
        }
        return 0;
    }
    1
}

/// VA 00a46420 の薄いラッパではなく、HkArr の使用確認用ダミーを避けるための参照。
pub fn _hkarr_ref(a: &HkArr<i32>) -> i32 {
    a.size()
}
