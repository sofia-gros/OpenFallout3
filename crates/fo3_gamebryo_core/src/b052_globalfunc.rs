//! 共有ヘルパ群の下書き。
//!
//! 対応表引き、連結リスト走査、骨格の腕インデックス初期化、
//! 参照オブジェクト生成、バイト順交換、文字列一覧の構築などを表す。

/// 対応表引き。表がある場合だけ引きシームを呼び、無ければ 0 を返す。
pub fn lookup_in_map(present: bool, key: i32, lookup: &mut dyn FnMut(i32) -> i64) -> i64 {
    if present { lookup(key) } else { 0 }
}

/// 連結ノード（次位置とフラグ）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeNode {
    /// 次ノード位置（無ければ None）。
    pub next: Option<usize>,
    /// フラグ。
    pub flag: i32,
}

/// 先頭の次から辿り、フラグが 0 でない最初のノード位置を返す再帰走査。
pub fn find_next_flagged(nodes: &[FadeNode], head: usize) -> Option<usize> {
    let node = nodes[head].next?;
    if nodes[node].flag != 0 { return Some(node); }
    find_next_flagged(nodes, node)
}

/// 走査文脈。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TraversalContext {
    /// 現在オブジェクト有無。
    pub current_present: bool,
    /// 再帰フラグ。
    pub recurse: bool,
    /// 走査フラグ（1 固定）。
    pub flags: u32,
}

/// 有効判定ゲート付き走査。対象があり（強制または有効）なら文脈を作り、
/// 全体フックがある場合だけ走査シームを呼び、結果は強制フラグを返す。
pub fn gated_traversal(present: bool, force: bool, enabled: bool, recurse: bool,
    has_global_hook: bool, traverse: &mut dyn FnMut(&TraversalContext)) -> bool {
    let mut result = false;
    if present && (force || enabled) {
        result = force;
        let ctx = TraversalContext { current_present: false, recurse, flags: 1 };
        if has_global_hook { traverse(&ctx); }
    }
    result
}

/// 片腕の骨インデックス三つ組。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArmIndices {
    /// 上腕。
    pub upper: i32,
    /// 前腕。
    pub fore: i32,
    /// 手。
    pub hand: i32,
}

/// 腕ターゲット状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArmState {
    /// 状態値。
    pub state: i32,
    /// 目標 a。
    pub target_a: f32,
    /// 目標 b。
    pub target_b: f32,
    /// 目標有効。
    pub target_active: bool,
}

/// 両腕ぶんの初期化結果。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ArmInit {
    /// 結果。
    pub result: bool,
    /// 左腕。
    pub left: ArmIndices,
    /// 右腕。
    pub right: ArmIndices,
    /// 腕状態（2 つ）。
    pub arms: [ArmState; 2],
}

/// 骨格がある場合に左右 6 つの骨を名前順に引き、妥当でなければ結果を偽にし、
/// 最後に 2 つの腕状態を初期化する。引きと妥当判定はシーム。
pub fn init_arm_indices(enabled: bool, has_skeleton: bool,
    find: &mut dyn FnMut(&str) -> i32, valid: &dyn Fn(&ArmIndices) -> bool) -> ArmInit {
    let mut out = ArmInit { result: enabled, ..Default::default() };
    if out.result && has_skeleton {
        out.left.upper = find("Bip01 L UpperArm");
        out.left.fore = find("Bip01 L ForeArm");
        out.left.hand = find("Bip01 L Hand");
        out.right.upper = find("Bip01 R UpperArm");
        out.right.fore = find("Bip01 R ForeArm");
        out.right.hand = find("Bip01 R Hand");
        if !valid(&out.left) { out.result = false; }
        if !valid(&out.right) { out.result = false; }
    }
    for i in 0..2 {
        out.arms[i].state = 0;
        out.arms[i].target_a = 0.0;
        out.arms[i].target_b = 0.0;
        out.arms[i].target_active = false;
    }
    out
}

/// 内側オブジェクト経由の値出し。基底処理シームを呼んでから、
/// 内側の値（無ければ 0）を出力欄へ書く。
pub fn write_inner_value(has_inner: bool, inner_value: i32, base: &mut dyn FnMut(), out_value: &mut i32) {
    base();
    *out_value = if has_inner { inner_value } else { 0 };
}

/// リンク先の差し替え。リンク先を一旦消し、キー値がある場合だけ
/// 表引きで得た対象の欄を新しいリンク先にする。最後に後処理シームを呼ぶ。
pub fn relink_via_table(link_target: &mut Option<i32>, node_key: i32,
    get_at: &mut dyn FnMut(i32) -> Option<Option<i32>>, finish: &mut dyn FnMut()) {
    *link_target = None;
    if node_key != 0 {
        if let Some(found) = get_at(node_key) {
            *link_target = found;
        }
    }
    finish();
}

/// 直列化データの保存。内側の値（無ければ 0）を読み取り境界を挟んで取得し、
/// インターフェースの欄書きシームへ渡してから保存シームを呼ぶ。
pub fn serialize_via_interface(has_inner: bool, inner_z: i32,
    write_field: &mut dyn FnMut(i32), save: &mut dyn FnMut()) {
    let z = if has_inner { inner_z } else { 0 };
    write_field(z);
    save();
}

/// 単項アクションを世界へ追加する際のゲートと警告。
/// 世界がロックされておらず対象順序条件を満たす場合だけ前追加を行い、
/// フラグに 0x30 が無ければ警告文を通知シームへ送ってから後追加を行う。
#[allow(clippy::too_many_arguments)]
pub fn add_unary_action(has_world_link: bool, has_holder: bool, has_world: bool,
    locked: bool, entity_rank: i32, flags: u32,
    add_pre: &mut dyn FnMut(), notify: &mut dyn FnMut(&str), add_post: &mut dyn FnMut()) {
    if !has_world_link { return; }
    if !has_holder { return; }
    if !has_world { return; }
    if !locked && entity_rank <= locked as i32 {
        add_pre();
        if flags & 0x30 == 0 {
            notify("A unary action is being added to the world before its target entities.\n");
            add_post();
        }
    }
}

/// 4 成分値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quat4 {
    /// x。
    pub x: f32,
    /// y。
    pub y: f32,
    /// z。
    pub z: f32,
    /// w。
    pub w: f32,
}

/// 変換出力。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TransformOutput {
    /// 第1の 4 成分。
    pub a: Quat4,
    /// 第2の 4 成分。
    pub b: Quat4,
    /// x 欄。
    pub x: f32,
    /// y 欄。
    pub y: f32,
    /// z 欄。
    pub z: f32,
    /// w 欄。
    pub w: f32,
    /// 値欄 04。
    pub value04: i32,
}

/// 内側の現在値がある場合はその 2 つの 4 成分と z を複写し、
/// 無い場合は 0 で埋める出力構築。基底処理シームを先に呼ぶ。
pub fn build_transform_output(inner: Option<(Quat4, Quat4, f32)>,
    x: f32, y: f32, w: f32, base: &mut dyn FnMut(&mut TransformOutput)) -> TransformOutput {
    let mut out = TransformOutput::default();
    base(&mut out);
    out.x = x;
    out.y = y;
    out.w = w;
    match inner {
        Some((qa, qb, z)) => { out.a = qa; out.b = qb; out.z = z; }
        None => { out.a = Quat4::default(); out.b = Quat4::default(); out.z = 0.0; }
    }
    out
}

/// 参照オブジェクトの新規生成（値として表す）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefObject {
    /// 参照数欄。
    pub ref_count: u32,
}

/// 参照オブジェクトを新しく作る。
pub fn create_ref_object() -> RefObject { RefObject::default() }

/// ばねノード生成時の共有カウンタ群（3 つ）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NodeCounters {
    /// 各カウンタ。
    pub counts: [u32; 3],
}

/// 排他区間シームの中でノード初期化シームを呼び、3 カウンタを順に増やす生成。
pub fn create_guarded_node(counters: &mut NodeCounters,
    enter: &mut dyn FnMut(), init: &mut dyn FnMut(), leave: &mut dyn FnMut()) {
    enter();
    init();
    counters.counts[0] += 1;
    counters.counts[1] += 1;
    counters.counts[2] += 1;
    leave();
}

/// 同一バイト順でなければブロックの 12 要素をバイト交換する。
pub fn endian_swap_block(same_endian: u8, block: Option<&mut [u32; 12]>) {
    if same_endian == 1 { return; }
    if let Some(b) = block {
        for i in 0..12 { b[i] = b[i].swap_bytes(); }
    }
}

/// 基底保存の前後で対象データの要素 4..=15 をバイト交換する（二重交換）。
/// フラグが 1 の場合は交換しない。
pub fn double_swap_around_save(flag: i32, mut data: Option<&mut [u32; 16]>,
    get_present: bool, save: &mut dyn FnMut()) {
    if flag != 1 && get_present {
        if let Some(d) = data.as_deref_mut() { for i in 4..=15 { d[i] = d[i].swap_bytes(); } }
    }
    save();
    if flag != 1 && get_present {
        if let Some(d) = data { for i in 4..=15 { d[i] = d[i].swap_bytes(); } }
    }
}

/// 読み込み済みオブジェクトの識別値をリンク欄へ複写してから後処理シームを呼ぶ。
pub fn copy_loaded_id(loaded: Option<i32>, link_field: &mut i32, finish: &mut dyn FnMut()) {
    if let Some(v) = loaded { *link_field = v; }
    finish();
}

/// 文字列一覧へ 3 件追加する。第1件は全体文字列シーム、第2件は整形シーム、
/// 第3件は座標を倍率（シーム）で拡大した点の文字列化シームの結果。
pub fn append_description_strings(list: &mut Vec<String>, coords: [f32; 3], scale: f32,
    first: &mut dyn FnMut() -> String, format_second: &mut dyn FnMut() -> String,
    format_point: &mut dyn FnMut([f32; 3]) -> String) {
    let r = first();
    list.push(r);
    let r = format_second();
    list.push(r);
    let p = [coords[0] * scale, coords[1] * scale, coords[2] * scale];
    let r = format_point(p);
    list.push(r);
}

/// 世界への保留追加の中核分岐（未束縛行のため部分着地）。
/// 保留数が上限に達し未送信量がある場合に上限で切り、送信シーム等を順に呼び、
/// エントリを保留配列へ追加する。それ以外は対象への追加シームを呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn world_add_entry(present: bool, has_target: bool, unk18: i32, pending_count: usize,
    unk30: u32, already_sent: bool, global_count: u32, buffer_base: u32,
    flush: &mut dyn FnMut(u32, u32), steps: &mut dyn FnMut(), prepare: &mut dyn FnMut(),
    pending_push: &mut dyn FnMut(), add_to_target: &mut dyn FnMut()) -> bool {
    if !present { return false; }
    let Some(_) = (if has_target { Some(()) } else { None }) else { return false };
    if unk18 > 0 && pending_count >= 100 && unk30 > 0 && !already_sent {
        let total = unk30.min(3000);
        let count = if total < global_count { total } else { global_count };
        let rest = total - count;
        flush(buffer_base + rest, count);
        steps();
        prepare();
        pending_push();
        return true;
    }
    add_to_target();
    false
}
