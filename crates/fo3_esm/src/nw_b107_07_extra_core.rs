//! ExtraDataList の中核操作系の行。リストは (種別, 値) ノード列でモデル化する。
pub type Node = (u8, u32);

/// 0040a250: ロック→基底後始末シーム。destroy なら全ノードを順に削除、
/// でなければ head を空にする。最後に 0x12 ワード分のゼロ化領域シームとロック解放。
pub fn r0040a250_clear(nodes: &mut Vec<Node>, destroy: bool, delete: &mut dyn FnMut(Node)) {
    if destroy {
        while let Some(n) = if nodes.is_empty() { None } else { Some(nodes.remove(0)) } { delete(n); }
    } else {
        nodes.clear();
    }
}

/// 0040a2d0: ロック取得シーム (呼び出し側) の後、ノード数を数える。
/// 保持カウンタを 1 減らし 0 になれば CAS 解放シームを呼ぶ。数を返す。
pub fn r0040a2d0_count(nodes: &[u32], hold_count: u32, cas_release: &mut dyn FnMut()) -> i32 {
    let mut count = 0i32;
    for _ in nodes { count += 1; }
    if hold_count.wrapping_sub(1) == 0 { cas_release(); }
    count
}

/// 0040a3f0: 種別が一致するノードを順に外し、キャッシュ無効化→削除シームを呼ぶ。
pub fn r0040a3f0_remove_type(nodes: &mut Vec<Node>, ty: u8, invalidate: &mut dyn FnMut(u8), delete: &mut dyn FnMut(Node)) {
    let mut i = 0;
    while i < nodes.len() {
        if nodes[i].0 == ty {
            let n = nodes.remove(i);
            invalidate(ty);
            delete(n);
        } else { i += 1; }
    }
}

/// 0040a4c0: 種別を持つか確認し、キャッシュにあればそれ、無ければ走査して
/// 見つけたらキャッシュ登録シームを通して返す。
pub fn r0040a4c0_get(nodes: &[Node], ty: u8, has_type: bool, cached: Option<u32>, cache_put: &mut dyn FnMut(u32)) -> Option<u32> {
    if !has_type { return None; }
    if let Some(c) = cached { return Some(c); }
    for n in nodes {
        if n.0 == ty { cache_put(n.1); return Some(n.1); }
    }
    None
}

/// 0040a590: ビット集合に code が無ければ None。あれば code を持つノードの
/// 「直前ノード」を返す正典仕様 (先頭一致なら None 相当の直前なし)。
pub fn r0040a590_find_prev(nodes: &[Node], code: u8, bits_has: bool) -> Option<u32> {
    if !bits_has { return None; }
    let mut prev: Option<u32> = None;
    for n in nodes {
        if n.0 == code { return prev; }
        prev = Some(n.1);
    }
    prev
}

/// 0040a6b0 (部分): コピー可能な追加データだけを外す走査。本体の種別判定はシーム。
pub fn r0040a6b0_remove_copyable(nodes: &mut Vec<Node>, copyable: &mut dyn FnMut(&Node) -> bool, delete: &mut dyn FnMut(Node)) {
    let mut i = 0;
    while i < nodes.len() {
        if copyable(&nodes[i]) { delete(nodes.remove(i)); } else { i += 1; }
    }
}

/// 0040a740 (部分): 永続でないセルデータを外す走査。種別分岐はシーム。
pub fn r0040a740_prune(nodes: &mut Vec<Node>, keep: &mut dyn FnMut(&Node) -> bool, delete: &mut dyn FnMut(Node)) {
    let mut i = 0;
    while i < nodes.len() {
        if !keep(&nodes[i]) { delete(nodes.remove(i)); } else { i += 1; }
    }
}

/// 0040a7e0 (部分): リスト比較。スクリプト/所有者を比較しない場合は種別 0x0d/0x21 の
/// 存在規則が先行するなど分岐が大きいため、本体はシーム。
pub fn r0040a7e0_compare(other: &[Node], compare_script_owner: bool, seam: &mut dyn FnMut(&[Node], bool) -> bool) -> bool {
    seam(other, compare_script_owner)
}

/// 0040a870: 両方向の比較。対象リストの各「対象になる」要素について相手側を引き、
/// 無いか比較シームが真なら different=true で打ち切る。逆方向も同じ。
/// 最後に件数が違えば、相手に無い種別が自リストに無いか追加で確認する。
pub fn r0040a870_compare_lists(
    own: &[Node], other: &[Node],
    relevant: &mut dyn FnMut(&Node) -> bool,
    differs: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    let find = |l: &[Node], ty: u8| l.iter().find(|n| n.0 == ty).map(|n| n.1);
    let mut different = false;
    for w in other {
        if relevant(w) {
            match find(own, w.0) {
                None => { different = true; break; }
                Some(e) => if differs(e, w.1) { different = true; break; }
            }
        }
    }
    if !different {
        for w in own {
            if relevant(w) {
                match find(other, w.0) {
                    None => { different = true; break; }
                    Some(e) => if differs(e, w.1) { different = true; break; }
                }
            }
        }
    }
    if own.len() != other.len() {
        for w in own {
            if relevant(w) && find(other, w.0).is_none() { different = true; break; }
        }
    }
    different
}

/// 0040bfc0 (部分): 特定種別集合の存在判定。本体の種別集合分岐はシーム。
pub fn r0040bfc0_has_any(nodes: &[Node], seam: &mut dyn FnMut(&[Node]) -> bool) -> bool { seam(nodes) }
/// 0040c080 (部分): 種別 0x16 を含めるかで集合が変わる存在判定。本体はシーム。
pub fn r0040c080_has_any(nodes: &[Node], include16: bool, seam: &mut dyn FnMut(&[Node], bool) -> bool) -> bool { seam(nodes, include16) }

/// 0040ecb0: extra が無ければ即帰る。種別で直前ノードを探し (0040a590)、
/// あれば直前の次を extra の次へ、無ければ head を extra の次へ。カウンタ類を進める。
pub fn r0040ecb0_remove(nodes: &mut Vec<Node>, extra: Option<Node>, free_it: bool, free: &mut dyn FnMut(Node)) -> u32 {
    let Some(e) = extra else { return 0 };
    if let Some(pos) = nodes.iter().position(|n| *n == e) { nodes.remove(pos); }
    if free_it { free(e); }
    1 // 増加カウンタの観測値 (本体はグローバル/TLS の 2 カウンタ)
}

/// 0040edc0: テーブル差し替え後に 0040a250(1) 相当の全削除。
pub fn r0040edc0_cleanup(nodes: &mut Vec<Node>, delete: &mut dyn FnMut(Node)) -> u32 {
    r0040a250_clear(nodes, true, delete);
    0x00db59e8
}

/// 00411820: 種別 0x1a の要素があれば、項目へ通知シーム→条件付きで管理者シーム→
/// 項目を空にし、その要素を除去 (0040ecb0, free=true)。
pub fn r00411820_clear_entry(nodes: &mut Vec<Node>, entry: Option<u32>, manager_active: bool, notify: &mut dyn FnMut(u32), manager: &mut dyn FnMut(u32), free: &mut dyn FnMut(Node)) {
    if let Some(item) = entry {
        notify(item);
        if manager_active { manager(item); }
        r0040ecb0_remove(nodes, Some((0x1a, item)), true, free);
    }
}

/// 00413070: receiver があり対象の仮想判定が 0 でなければ、種別 0x0c の要素を引き、
/// その callback があり対象のフィールド 0x0f が 0 でなければ、要素を取り除いてから
/// callback へ対象を渡す。
pub fn r00413070_maybe_dispatch(
    has_receiver: bool, target_valid: bool, extra: Option<u32>, has_callback: bool, target_field: i32,
    remove: &mut dyn FnMut(u32), dispatch: &mut dyn FnMut(),
) {
    if !has_receiver { return; }
    if !target_valid { return; }
    if let Some(e) = extra {
        if has_callback && target_field != 0 {
            remove(e);
            dispatch();
        }
    }
}

/// 004130d0 (部分): 基底リスト処理の本体はシーム。
pub fn r004130d0_base_list(a: i32, b: i32, seam: &mut dyn FnMut(i32, i32)) { seam(a, b); }
/// 004133f0: 種別 0x7e の要素が無ければ false。あれば件数シームで数え、>0 を返す。
pub fn r004133f0_has_ref(extra: Option<u32>, value: i32, count_of: &mut dyn FnMut(u32, i32) -> i32) -> bool {
    let Some(e) = extra else { return false };
    count_of(e, value) > 0
}
/// 00413430 (部分): 先頭要素探索の本体はシーム。
pub fn r00413430_find_first(seam: &mut dyn FnMut() -> i32) -> i32 { seam() }
/// 00413bf0 (部分): 引数付き処理の本体はシーム。
pub fn r00413bf0_process(arg: i32, seam: &mut dyn FnMut(i32)) { seam(arg); }
