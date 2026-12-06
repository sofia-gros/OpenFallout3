//! B101: XML パックファイル読み込み群 (台帳 G031、VA 00a48780〜00a49950)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! VA 00a48970 は巨大なため、主ループの分岐骨格と末尾の future 解決を実装し、
//! 要素内処理の詳細はシームに分離した部分着地とする。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

/// fixup 1 件 (VA 00a48780)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Slot7Fixup {
    pub id: i32,
    pub offset: i32,
}

/// VA 00a48780: tracker で key を解決できた場合は sink へ流し、global があれば
/// パッチし、各 fixup は resolver 成功時に直接パッチ、失敗時は tracker へ登録する。
#[allow(clippy::too_many_arguments)]
pub fn apply_fixups(
    key: i32,
    base: i32,
    has_global: bool,
    global: (i32, i32),
    fixups: &[Slot7Fixup],
    tracker_id: &mut dyn FnMut(i32) -> i32,
    tracker_found: &mut dyn FnMut(i32) -> bool,
    tracker_value: &mut dyn FnMut(i32) -> i32,
    tracker_done: &mut dyn FnMut(i32),
    sink_value: &mut dyn FnMut(i32, i32),
    patch_global: &mut dyn FnMut(i32, i32),
    resolver_get: &mut dyn FnMut(i32) -> Option<i32>,
    patch: &mut dyn FnMut(i32, i32),
    tracker_get: &mut dyn FnMut(i32) -> i32,
    tracker_register: &mut dyn FnMut(i32, i32),
    make_location: &mut dyn FnMut(i32, i32) -> i32,
) {
    let id = tracker_id(key);
    if tracker_found(id) {
        sink_value(base, tracker_value(id));
        tracker_done(id);
    }
    if has_global {
        patch_global(global.0 + base, global.1);
    }
    for f in fixups {
        match resolver_get(f.id) {
            Some(target) => patch(target, f.offset + base),
            None => {
                let v = tracker_get(f.id);
                let location = f.offset + base;
                let registered = make_location(location, v);
                tracker_register(f.id, registered);
            }
        }
    }
}

/// VA 00a48890 (コンストラクタ骨格): クラス表へ静的クラスを追加して登録し、
/// ワールドとリスナを生成する。実体はシームで受ける。
pub fn registry_ctor(
    classes: &mut Vec<i32>,
    static_class: i32,
    register: &mut dyn FnMut(i32),
    make_world: &mut dyn FnMut() -> i32,
    make_listener: &mut dyn FnMut(i32) -> i32,
    world_out: &mut i32,
    listener_out: &mut i32,
) {
    classes.push(static_class);
    register(*classes.last().unwrap());
    *world_out = make_world();
    *listener_out = make_listener(*world_out);
}

/// VA 00a49480: kind==1 の入力なら count を減らし、kind==2 なら増やし、
/// 最後に後処理シームを呼ぶ。
pub fn count_input(count: &mut i32, kind: i32, finish: &mut dyn FnMut()) {
    if *count > 0 {
        if kind == 1 {
            *count -= 1;
        } else if kind == 2 {
            *count += 1;
        }
    }
    finish();
}

/// VA 00a494d0: カウンタを増やして本体シームを呼び、カウンタを戻す。
pub fn guarded_call(counter: &mut i32, args: (i32, i32, i32), body: &mut dyn FnMut(i32, i32, i32)) {
    *counter += 1;
    body(args.0, args.1, args.2);
    *counter += -1;
}

/// ハンドル 1 件 (VA 00a49610)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Handle {
    pub block: i32,
    pub next: i32,
}

/// VA 00a49610: index から next チェーンを辿り各スロットへ値を書き、
/// 最後に後処理シームを呼ぶ。
pub fn fill_handles(handles: &mut [Handle], value: i32, index: i32, finish: &mut dyn FnMut(i32, i32)) {
    let mut cursor = index;
    if index != -1 {
        while cursor != -1 {
            handles[cursor as usize].block = value;
            cursor = handles[cursor as usize].next;
        }
    }
    finish(value, index);
}

/// VA 00a49670: スコープを用意して v14 を呼び、成功時のみ v0c を呼び、
/// スコープ後片付けをして結果を返す。
pub fn read_element_node(
    v14: &mut dyn FnMut() -> i32,
    v0c: &mut dyn FnMut() -> i32,
    cleanup: &mut dyn FnMut(),
) -> i32 {
    let mut result = v14();
    if result == 0 {
        result = v0c();
        cleanup();
        return result;
    }
    cleanup();
    result
}

/// VA 00a49730: ノード読み取り後、要素種別に応じて深さ管理と再帰読み取りを行う。
#[allow(clippy::too_many_arguments)]
pub fn read_node(
    read: &mut dyn FnMut() -> i32,
    stop: bool,
    node_kind: i32, // 0=要素, 1=終端, 2=その他
    class_attr: Option<&str>,
    elem_name: &str,
    depth: &mut i32,
    read_objects: bool,
    is_known_class: &mut dyn FnMut(Option<&str>) -> bool,
    read_element: &mut dyn FnMut() -> i32,
) -> i32 {
    let mut result = read();
    if result == 0 && !stop {
        if node_kind == 0 {
            let is_hkobject = elem_name == "hkobject";
            if !(*depth > 0) && (!is_hkobject && !is_known_class(class_attr)) {
                // 原典: 条件成立時は深さを変えず何もしない
            } else if read_objects && !is_hkobject && is_known_class(class_attr) {
                result = read_element();
            } else {
                *depth += 1;
                let name_attr_is_attributes = class_attr == Some("attributes");
                if elem_name != "hkparam" && !name_attr_is_attributes {
                    *depth -= 1;
                    result = read_element();
                }
            }
        } else if node_kind == 1 && *depth > 0 {
            *depth -= 1;
        }
    }
    result
}

/// VA 00a498a0: 引数順を (a, d, b) に並べ替えて下位シームを呼ぶ。
pub fn reorder_call(a: i32, b: i32, _c: i32, d: i32, f: &mut dyn FnMut(i32, i32, i32) -> i32) -> i32 {
    f(a, d, b)
}

/// VA 00a49920: 時刻シームの結果を添えて仮想呼び出しシームを呼ぶ。
pub fn call_with_time(value: i32, now: &mut dyn FnMut() -> i32, v10: &mut dyn FnMut(i32, i32)) {
    let t = now();
    v10(value, t);
}

/// VA 00a49950: ストリーム先頭を覗いて形式を判定する (0=不明, 1=バイナリ,
/// 2=パックファイルマジック一致, 3=XML 系タグ一致)。
pub fn detect_format(buf: &[u8], magic: [u8; 2]) -> i32 {
    if buf.len() < 2 {
        return 0;
    }
    if buf[0] == magic[0] && buf[1] == magic[1] {
        return 2;
    }
    if let Some(pos) = buf.iter().position(|&c| c == b'<') {
        let rest = &buf[pos..];
        for tag in ["<?xml", "<hkpackfile", "<hksection"] {
            let n = tag.len().min(rest.len());
            if rest[..n] == tag.as_bytes()[..n] && n == tag.len() {
                return 3;
            }
        }
    }
    1
}

/// VA 00a48970 (部分着地): XML 要素名による 3 分岐の振り分けと、
/// 末尾の future 名前解決ループの骨格。要素内の詳細処理はシーム。
pub fn parse_loop(
    next_node: &mut dyn FnMut() -> Option<(String, bool)>,
    on_object: &mut dyn FnMut(),
    on_section: &mut dyn FnMut(),
    on_version: &mut dyn FnMut(),
    on_text_error: &mut dyn FnMut() -> bool,
) -> i32 {
    loop {
        match next_node() {
            None => break,
            Some((name, is_end)) => {
                if !is_end {
                    if name == "hkobject" {
                        on_object();
                    } else if name == "hksection" {
                        on_section();
                    } else if name == "hkpackfile" {
                        on_version();
                    } else {
                        return 1;
                    }
                } else if on_text_error() {
                    return 1;
                }
            }
        }
    }
    0
}

/// VA 00a48970 (末尾): future 表を走査し、'@' で始まる名前について
/// 接頭辞を除いた複製を作り、エントリチェーンを辿って登録する。
pub fn resolve_futures(
    names: &[String],
    entries: &[Vec<i32>],
    register: &mut dyn FnMut(String, i32),
) {
    for (i, s) in names.iter().enumerate() {
        if !s.starts_with('#') && s.starts_with('@') {
            let copy = s[1..].to_string();
            for e in &entries[i] {
                register(copy.clone(), *e);
            }
        }
    }
}
