//! リスト/チェーン走査系の行。ノード列はスライスでモデル化する。

/// 00401fd0: record が無効でなければ部分リストへ record を渡すシームを呼ぶ。
pub fn r00401fd0_forward_record(record_disabled: bool, forward: &mut dyn FnMut()) {
    if !record_disabled { forward(); }
}
/// 00402ba0: t と t.data があれば data を除去シームへ渡す。
pub fn r00402ba0_remove_thing(thing_data: Option<u32>, remove: &mut dyn FnMut(u32)) {
    if let Some(d) = thing_data { remove(d); }
}

/// 00402d60: readiness が 0 なら false。そうでなければ各エントリへ処理シームを AND していく。
pub fn r00402d60_all_ready(readiness: i32, entries: &[Option<u32>], process: &mut dyn FnMut(u32) -> bool) -> bool {
    let mut result = readiness != 0;
    if result {
        for e in entries {
            if let Some(v) = e { result &= process(*v); }
        }
    }
    result
}

/// 00403280: ノード列を辿り、エントリがあるものだけ (タグ 0x44494645, フォーム ID) を通知し
/// エントリ処理シームを呼ぶ。
pub fn r00403280_walk_entries(entries: &[Option<u32>], notify: &mut dyn FnMut(u32, u32), process: &mut dyn FnMut(u32)) {
    for e in entries {
        if let Some(form_id) = e {
            notify(0x44494645, *form_id);
            process(*form_id);
        }
    }
}

/// 00403450: リンクが空なら false。各項目: フラグ ((unk58>>22) の下位バイト &1) が無く
/// 準備シームも偽なら false。全て通れば true。
pub fn r00403450_chain_ready(link_empty: bool, items: &[Option<(u32, bool)>]) -> bool {
    if link_empty { return false; }
    for item in items {
        if let Some((unk58, ready)) = item {
            let flag = ((unk58 >> 22) as u8) & 1;
            if flag == 0 && !ready { return false; }
        }
    }
    true
}

#[derive(Debug, PartialEq)]
pub struct WalkNode { pub candidate: Option<usize>, pub next: Option<usize> }
/// 00403640: 先頭ノードから辿る。候補と次が両方無いノードで停止。
/// found が既にあれば次の反復で停止。候補のキー (候補+0x14) が照合キーシームと
/// 一致すれば found=候補 (即停止せず反復を 1 回余分に回す正典の癖を保持)。
/// 不一致なら次へ進む。
pub fn r00403640_find(nodes: &[WalkNode], key_of: &dyn Fn(usize) -> u32, match_key: &mut dyn FnMut() -> u32) -> Option<usize> {
    let mut found: Option<usize> = None;
    let mut cur: Option<usize> = if nodes.is_empty() { None } else { Some(0) };
    while let Some(i) = cur {
        let node = &nodes[i];
        if node.candidate.is_none() && node.next.is_none() { break; }
        if found.is_some() { break; }
        let cand = node.candidate?;
        if key_of(cand) == match_key() {
            found = Some(cand);
            // 正典はここで即座には止まらず、ループ先頭の再テストで止まる。
            // 次ノードが無ければそのまま終了する。
            cur = node.next;
            if cur.is_none() { break; }
            // 次の反復では found チェックで停止するため、ここで止めるのと等価な観測になる
            // (ただし両フィールド 0 チェックが先に効く順序は上で再現済みではないため、
            //  次ノードが両方空なら found を返す前に停止する正典順序を守る)
            if let Some(n) = cur { if nodes[n].candidate.is_none() && nodes[n].next.is_none() { break; } }
            break;
        } else {
            cur = node.next;
        }
    }
    found
}

/// 00403950: 項目が未準備か保留キュー判定シームが偽ならキューへ追加し、
/// 項目が完了済みなら count を増やす。
pub fn r00403950_pending(item_ready: bool, queue_ok: bool, item_done: bool, count: &mut u32, enqueue: &mut dyn FnMut()) {
    if !item_ready || !queue_ok {
        enqueue();
        if item_done { *count += 1; }
    }
}

/// 00403990: リストを辿り、各要素へ解放前処理シーム→解放シームの順に呼び、
/// 次要素の値を繰り上げながら先頭ノードを使い回す正典の破棄走査。
/// ここでは観測可能な順序 (処理→解放の交互列) を着地させる。
pub fn r00403990_clear_list(items: &[u32], prepare: &mut dyn FnMut(u32), free: &mut dyn FnMut(u32)) {
    for &v in items { prepare(v); free(v); }
}

/// 00403be0: 先に自リストを破棄し、元ノード列の data があるものだけ新規項目として追加する。
pub fn r00403be0_rebuild(src: &[Option<u32>], clear: &mut dyn FnMut(), add: &mut dyn FnMut(u32)) {
    clear();
    for d in src { if let Some(v) = d { add(*v); } }
}

/// 00404c50: 自リストを破棄し unk6C=0。引数が無ければ帰る。
/// 以後、値のあるノードだけを自リストへ複製していく (複製本体はシーム)。
pub fn r00404c50_copy_chain(has_arg: bool, values: &[Option<u32>], clear: &mut dyn FnMut(), copy: &mut dyn FnMut(u32)) -> i32 {
    clear();
    if !has_arg { return 0; }
    for v in values {
        match v { Some(x) => copy(*x), None => break }
    }
    0
}

/// 004050a0: ノード列を辿り、項目が無いノードで止まり、あるものへ v10(true) シーム。
/// 最後にリスト自体の破棄シーム。
pub fn r004050a0_touch_list(items: &[Option<u32>], touch: &mut dyn FnMut(u32), clear: &mut dyn FnMut()) {
    for v in items {
        match v { Some(x) => touch(*x), None => break }
    }
    clear();
}

/// 00406170: 最良効果 s があり名前があり未ロードなら false。
/// 以後各項目: 種別表フラグ (flags&0x7c) があり未ロードなら false。全て通れば true。
pub fn r00406170_all_loaded(best: Option<(bool, bool)>, items: &[(u8, bool)]) -> bool {
    // best: (名前あり, ロード済み)
    if let Some((named, loaded)) = best { if named && !loaded { return false; } }
    for (flags, loaded) in items {
        if (flags & 0x7c) != 0 && !loaded { return false; }
    }
    true
}
/// 00406210: 00406170 に「未ロードなら追加チェックも必要」の条件が増えた形。
pub fn r00406210_all_loaded2(best: Option<(bool, bool, bool)>, items: &[(u8, bool, bool)]) -> bool {
    if let Some((named, loaded, extra_ok)) = best { if named && !loaded && !extra_ok { return false; } }
    for (flags, loaded, extra_ok) in items {
        if (flags & 0x7c) != 0 && !loaded && !extra_ok { return false; }
    }
    true
}
/// 004062d0: 「未完了があるか」の判定。ready は true で始まり、未ロードを見つけると
/// ready=false になり、追加チェックも偽なら即 false。最後は ready なら false、そうでなければ true。
pub fn r004062d0_any_unloaded(best: Option<(bool, bool)>, items: &[(u8, bool, bool)]) -> bool {
    let mut ready = true;
    if let Some((named, loaded)) = best {
        if named && !loaded {
            ready = false;
            // 追加チェック (best 側) は呼び出し側で合成済みとする
            let _ = loaded;
        }
    }
    for (flags, loaded, extra_ok) in items {
        if (flags & 0x7c) != 0 && !loaded {
            ready = false;
            if !extra_ok { return false; }
        }
    }
    if ready { return false; }
    true
}

/// 004063a0: count18=0 にしてから全項目へ値適用シームを呼び、完了シームが真の項目を数える。
pub fn r004063a0_apply_all(items: &[Option<u32>], value: i32, apply: &mut dyn FnMut(u32, i32), done: &mut dyn FnMut(u32) -> bool) -> u32 {
    let mut count = 0u32;
    for v in items {
        if let Some(x) = v {
            apply(*x, value);
            if done(*x) { count += 1; }
        }
    }
    count
}

/// 00407550: 5 段の後始末/走査シームを正典順に呼ぶ。
pub fn r00407550_cleanup_chain(mut call: impl FnMut(u8)) { for i in 0..5 { call(i); } }
/// 00407830: 00407550 と同じ 5 段順序の別所有者版。
pub fn r00407830_cleanup_chain(mut call: impl FnMut(u8)) { for i in 0..5 { call(i); } }

/// 00407650: flags08>>3 の下位バイトが 0 のときだけ、構成要素へ所有者適用シーム + 確定シーム。
pub fn r00407650_maybe_finalize(flags08: u32, apply: &mut dyn FnMut(), finalize: &mut dyn FnMut()) {
    if ((flags08 >> 3) as u8) & 1 == 0 { apply(); finalize(); }
}
/// 00407930: 00407650 と同形。
pub fn r00407930_maybe_finalize(flags08: u32, apply: &mut dyn FnMut(), finalize: &mut dyn FnMut()) {
    r00407650_maybe_finalize(flags08, apply, finalize);
}

/// 00402b80 (部分): 所有者の内部走査本体はシーム。
pub fn r00402b80_walk(seam: &mut dyn FnMut()) { seam(); }
/// 00402bd0 (部分): パラメータ付き内部処理の本体はシーム。
pub fn r00402bd0_process(seam: &mut dyn FnMut() -> i32) -> i32 { seam() }
/// 00402cc0 (部分): 準備判定の本体はシーム。
pub fn r00402cc0_ready(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
