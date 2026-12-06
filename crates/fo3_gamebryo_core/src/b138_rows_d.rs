//! B138 行グループ D（台帳 S015）: 呼び出し順序が本体である行群と
//! リスト走査ループの行群。副作用は Events へ発生順に記録し、
//! 未モデル化 callee はクロージャシームとして分離する。

use crate::b138_seams::Events;

// ---- S015:2 — 結果が正ならグローバルへ定数関数値を書き対象へ (1)、
// そうでなければ 0.0 を書き対象へ (0) を渡す行。
pub fn s015_2_update(
    ev: &mut Events,
    query: &mut dyn FnMut() -> i32,
    target_call: &mut dyn FnMut(&mut Events, i32),
    const_value: f32,
) {
    let result = query();
    if result > 0 {
        ev.record(format!("global_write:{const_value}"));
        target_call(ev, 1);
    } else {
        ev.record0("global_write:0.0");
        target_call(ev, 0);
    }
}

// ---- S015:25 — 更新→時刻取得→更新→フラグ消去の順序行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x25 {
    pub time: f32,
    pub m5d: bool,
}
pub fn s015_25_update(
    obj: &mut S015x25,
    ev: &mut Events,
    upd_first: &mut dyn FnMut(&mut Events),
    now: &mut dyn FnMut() -> f32,
    upd_second: &mut dyn FnMut(&mut Events),
) {
    upd_first(ev);
    obj.time = now();
    upd_second(ev);
    obj.m5d = false;
}

// ---- S015:46 — 更新→メディア再生 (値58, 状態の値78)→更新の順序行。
pub fn s015_46_update(
    ev: &mut Events,
    value58: i32,
    nested78: i32,
    upd_first: &mut dyn FnMut(&mut Events),
    play: &mut dyn FnMut(&mut Events, i32, i32),
    upd_last: &mut dyn FnMut(&mut Events),
) {
    upd_first(ev);
    play(ev, value58, nested78);
    upd_last(ev);
}

// ---- S015:61 — 両グローバルがあれば解放し、フラグへ 4 を立てる行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x61 {
    pub g_first: usize,
    pub g_second: usize,
    pub flags: u32,
}
pub fn s015_61_release(g: &mut S015x61, release: &mut dyn FnMut(usize)) {
    if g.g_first != 0 && g.g_second != 0 {
        release(g.g_second);
        g.flags |= 4;
    }
}

// ---- S015:350 — フラグ bit1 が立ち両グローバルがあれば仮想スロットを
// 呼び、bit1 を落とす行。
pub fn s015_350_maybe(flags: &mut u32, g_first: usize, g_second: usize, slot: &mut dyn FnMut()) {
    if (*flags & 2) != 0 && g_first != 0 && g_second != 0 {
        slot();
        *flags &= !2u32;
    }
}

// ---- S015:90 — グローバルが無ければサービスから取得して保持する行。
pub fn s015_90_lazy(slot: &mut Option<usize>, fetch: &mut dyn FnMut() -> usize) -> usize {
    if slot.is_none() {
        *slot = Some(fetch());
    }
    slot.unwrap()
}

// ---- S015:98 — ベース処理の後、引数がプレイヤー全局と一致すれば更新を呼ぶ行。
pub fn s015_98_update(arg: usize, player: usize, base: &mut dyn FnMut(usize), update: &mut dyn FnMut()) {
    base(arg);
    if arg == player {
        update();
    }
}

// ---- S015:145 — 更新の後、リンク先がプレイヤーなら更新を呼ぶ行。
pub fn s015_145_update(link_value: usize, player: usize, upd_first: &mut dyn FnMut(), upd_second: &mut dyn FnMut()) {
    upd_first();
    if link_value == player {
        upd_second();
    }
}

// ---- S015:117 — 更新の後、参照先アクターがプレイヤーなら全局フラグを消す行。
pub fn s015_117_update(global_flag: &mut bool, ref_actor: usize, player: usize, upd: &mut dyn FnMut()) {
    upd();
    if ref_actor == player {
        *global_flag = false;
    }
}

// ---- S015:151 — 同型で対象取得の経路が違う行。
pub fn s015_151_update(global_flag: &mut bool, target_value: usize, player: usize, upd: &mut dyn FnMut()) {
    upd();
    if target_value == player {
        *global_flag = false;
    }
}

// ---- S015:276 — スケールを 1.0 に戻し更新し、対象アクターが
// プレイヤーなら更新を呼ぶ行。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x276 {
    pub scale: f32,
}
pub fn s015_276_update(obj: &mut S015x276, target_actor: usize, player: usize, upd_first: &mut dyn FnMut(), upd_second: &mut dyn FnMut()) {
    obj.scale = 1.0;
    upd_first();
    if target_actor == player {
        upd_second();
    }
}

// ---- S015:158 — ベース処理の後、ストリームモードでなく引数が
// プレイヤーなら更新を呼ぶ行。
pub fn s015_158_update(actor: usize, player: usize, stream_mode: bool, base: &mut dyn FnMut(usize), update: &mut dyn FnMut()) {
    base(actor);
    if !stream_mode && actor == player {
        update();
    }
}

// ---- S015:202 — 先頭から順にノードを取り出し解放するループ行。
// 走査順と、各ノードの解放前に次を控える順序が本体。
pub fn s015_202_drain(nodes: Vec<usize>, free_node: &mut dyn FnMut(usize)) {
    let mut head = nodes.into_iter().peekable();
    while let Some(node) = head.next() {
        free_node(node);
    }
}

// ---- S015:296 — リストを辿り、対象を持つノードだけ仮想スロット24を呼ぶ行。
pub fn s015_296_walk(nodes: &[Option<usize>], arg: usize, call: &mut dyn FnMut(usize, usize)) {
    for node in nodes {
        if let Some(obj) = node {
            call(*obj, arg);
        }
    }
}

// ---- S015:154 — リストを辿り、対象を持つノードへテーブル適用を呼ぶ行。
pub fn s015_154_walk(nodes: &[Option<usize>], argument: usize, apply: &mut dyn FnMut(usize, usize)) {
    for node in nodes {
        if let Some(obj) = node {
            apply(*obj, argument);
        }
    }
}

// ---- S015:21 — 末尾かつ対象なしのノードで早期 return する走査行。
// それ以外のノードは順に対象の仮想スロット13を呼ぶ。
pub fn s015_21_walk(nodes: &[Option<usize>], arg: usize, call: &mut dyn FnMut(usize, usize)) {
    let n = nodes.len();
    for (i, node) in nodes.iter().enumerate() {
        let is_last = i + 1 == n;
        if is_last && node.is_none() {
            return;
        }
        if let Some(item) = node {
            call(*item, arg);
        }
    }
}

// ---- S015:243 — 同型で仮想スロット10を呼ぶ行。
pub fn s015_243_walk(nodes: &[Option<usize>], arg: usize, call: &mut dyn FnMut(usize, usize)) {
    let n = nodes.len();
    for (i, node) in nodes.iter().enumerate() {
        let is_last = i + 1 == n;
        if is_last && node.is_none() {
            return;
        }
        if let Some(item) = node {
            call(*item, arg);
        }
    }
}

// ---- S015:175 — テーブルから得たリストを辿る行: 空でない間、
// アイテムを控えてから次へ進み、アイテムがあればリセット (真) を呼ぶ。
pub fn s015_175_walk(nodes: &[Option<usize>], empty: &[bool], reset: &mut dyn FnMut(usize, bool)) {
    let mut i = 0;
    while i < nodes.len() && !empty[i] {
        let item = nodes[i];
        i += 1;
        if let Some(item) = item {
            reset(item, true);
        }
    }
}

// ---- S015:12 — 名前表の線形探索: 一致 (大文字小文字無視, 0x40 文字まで)
// が見つかるまで走査し、無ければ -1。
pub fn s015_12_find(entries: &[&str], name: &str, compare: &mut dyn FnMut(&str, &str, usize) -> i32) -> i32 {
    let mut result: i32 = -1;
    let count = entries.len() as i32;
    let mut i: i32 = 0;
    while i < count && result == -1 {
        if compare(name, entries[i as usize], 0x40) == 0 {
            result = i;
        }
        i += 1;
    }
    result
}

// ---- S015:373 — リスト全ノードの対象を処理し、最後にリスト後処理を呼ぶ行。
pub fn s015_373_walk(nodes: &[Option<usize>], context: usize, process: &mut dyn FnMut(usize, usize), finish: &mut dyn FnMut()) {
    for node in nodes {
        if let Some(item) = node {
            process(*item, context);
        }
    }
    finish();
}

// ---- S015:271 — 準備ができていなければ偽、できていれば位置と
// フィールド1c で判定する行。
pub fn s015_271_check(
    ready: Option<usize>,
    f1c: f32,
    position: &mut dyn FnMut(usize) -> usize,
    judge: &mut dyn FnMut(usize, f32) -> bool,
) -> bool {
    let a = match ready {
        Some(a) => a,
        None => return false,
    };
    judge(position(a), f1c)
}

// ---- S015:264 — 対象をキャストでき、生存していれば位置と
// フィールド1c で判定する行。
pub fn s015_264_check(
    casted: Option<usize>,
    is_dead: &mut dyn FnMut(usize) -> bool,
    f1c: f32,
    position: &mut dyn FnMut(usize) -> usize,
    judge: &mut dyn FnMut(usize, f32) -> bool,
) -> bool {
    let c = match casted {
        Some(c) => c,
        None => return false,
    };
    if is_dead(c) {
        return false;
    }
    judge(position(c), f1c)
}

// ---- S015:111 — ID から引き、検証を通れば問い合わせ結果を返す行。
pub fn s015_111_query(
    id: u32,
    resolve: &mut dyn FnMut(u32) -> Option<usize>,
    check: &mut dyn FnMut(usize) -> bool,
    query: &mut dyn FnMut(usize) -> usize,
) -> usize {
    if let Some(form) = resolve(id) {
        if check(form) {
            return query(form);
        }
    }
    0
}

// ---- S015:269 — フォームID から引き、準備ができていれば値を返す行。
pub fn s015_269_value(
    form_id: u32,
    resolve: &mut dyn FnMut(u32) -> Option<usize>,
    ready: &mut dyn FnMut(usize) -> bool,
    value: &mut dyn FnMut(usize) -> i32,
) -> i32 {
    if let Some(form) = resolve(form_id) {
        if ready(form) {
            return value(form);
        }
    }
    0
}

// ---- S015:284 — 内部判定が真なら適用 (1.0) を呼ぶ行。
pub fn s015_284_maybe(args: (i32, i32, i32, i32), inner: &mut dyn FnMut(i32, i32, i32, i32) -> bool, apply: &mut dyn FnMut(f32)) -> bool {
    let r = inner(args.0, args.1, args.2, args.3);
    if r {
        apply(1.0);
    }
    r
}

// ---- S015:392 — ハンドル検証が失敗したら仮想スロット (1) を呼び偽にする行。
pub fn s015_392_task(handle: usize, check: &mut dyn FnMut(usize, i32) -> bool, slot: &mut dyn FnMut(i32)) -> bool {
    let mut result = true;
    if !check(handle, 1) {
        slot(1);
        result = false;
    }
    result
}

// ---- S015:142 — プレイヤー値と対象が一致し、距離が 0.01 より大きければ真。
pub fn s015_142_pred(target: i32, player_value: Option<i32>, measure: &mut dyn FnMut() -> f32) -> bool {
    let pv = player_value.unwrap_or(0);
    if target == pv && measure() > 0.01 {
        return true;
    }
    false
}

// ---- S015:309 — 保持参照が無ければ戻り、変換できなければ戻り、
// 変換先の2呼び出しと更新を順に呼ぶ行。
pub fn s015_309_update(
    held: usize,
    convert: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize),
    slot: &mut dyn FnMut(usize),
    upd: &mut dyn FnMut(),
) {
    if held == 0 {
        return;
    }
    let a = convert(held);
    if a == 0 {
        return;
    }
    apply(a);
    slot(a);
    upd();
}

// ---- S015:189 — 更新の後、フォーム有効または時刻 0 のとき対象を
// 解決して適用 (対象, 振幅) を呼ぶ行。
pub fn s015_189_update(
    form_enabled: bool,
    time: f32,
    link: Option<usize>,
    amplitude: f32,
    upd: &mut dyn FnMut(),
    convert: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize, f32),
) {
    upd();
    if form_enabled || time == 0.0 {
        let target = link.map(|l| convert(l)).unwrap_or(0);
        apply(target, amplitude);
    }
}

// ---- S015:140 — 更新の後、設定フラグ bit1 が立てば対象を解決し
// 適用 (対象, -速度) を呼ぶ行。
pub fn s015_140_update(
    config_flags: u32,
    object: Option<usize>,
    speed: f32,
    upd: &mut dyn FnMut(),
    convert: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize, f32),
) {
    upd();
    let bit = (config_flags >> 1) as u8;
    if (bit & 1) != 0 {
        let target = object.map(|o| convert(o)).unwrap_or(0);
        apply(target, -speed);
    }
}

