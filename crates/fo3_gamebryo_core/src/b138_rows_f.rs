//! B138 行グループ F（台帳 S015）: 条件つき連鎖呼び出しの行群。
//! ベース処理→参照解決→ネストした条件呼び出しの順序が本体で、
//! 各段はクロージャシームとして分離する。

use crate::b138_seams::Events;

// ---- S015:206 — ベース処理の後、全局条件で対象の振る舞いを切り替える行。
pub fn s015_206_act(
    target: usize,
    g_present: bool,
    g_level: i32,
    base: &mut dyn FnMut(usize),
    act: &mut dyn FnMut(usize, i32, f32),
    fallback: &mut dyn FnMut(usize),
) {
    base(target);
    if g_present && g_level >= 2 {
        act(target, 1, 0.0);
    } else {
        fallback(target);
    }
}

// ---- S015:58 — 同型の行（アイテム経由で対象を得る）。
pub fn s015_58_act(
    item: usize,
    g_present: bool,
    g_level: i32,
    get: &mut dyn FnMut(usize) -> usize,
    base: &mut dyn FnMut(usize),
    set: &mut dyn FnMut(usize, i32, f32),
    fallback: &mut dyn FnMut(usize),
) {
    let a = get(item);
    base(item);
    if g_present && g_level >= 2 {
        set(a, 1, 0.0);
    } else {
        fallback(a);
    }
}

// ---- S015:222 — 更新の後、参照先アクターの子オブジェクトへ適用する行。
pub fn s015_222_update(
    ref_id: usize,
    upd: &mut dyn FnMut(),
    convert: &mut dyn FnMut(usize) -> usize,
    child: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize),
) {
    upd();
    if ref_id != 0 {
        let actor = convert(ref_id);
        if actor != 0 {
            let sub = child(actor);
            if sub != 0 {
                apply(sub);
            }
        }
    }
}

// ---- S015:96 — 更新の後、術者アクターの結果オブジェクトへ適用する行。
pub fn s015_96_update(
    caster: usize,
    upd: &mut dyn FnMut(),
    convert: &mut dyn FnMut(usize) -> usize,
    result_of: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize),
) {
    upd();
    if caster != 0 {
        let actor = convert(caster);
        if actor != 0 {
            let r = result_of(actor);
            if r != 0 {
                apply(r);
            }
        }
    }
}

// ---- S015:34 — ベース処理の後、状態 < 50 でアクター検証と本体が
// 揃えば本体へ状態 (1) を設定する行。
pub fn s015_34_update(
    state: i32,
    actor: usize,
    body: usize,
    base: &mut dyn FnMut(usize),
    check: &mut dyn FnMut(usize) -> bool,
    set_state: &mut dyn FnMut(usize, i32),
) {
    base(actor);
    if state < 50 && actor != 0 && check(actor) && body != 0 {
        set_state(body, 1);
    }
}

// ---- S015:503 — ベース処理の後、アクターのルートがあれば適用 (0, 1) 行。
pub fn s015_503_update(
    actor: usize,
    base: &mut dyn FnMut(usize),
    root_of: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize, i32, i32),
) {
    base(actor);
    let root = root_of(actor);
    if root != 0 {
        apply(root, 0, 1);
    }
}

// ---- S015:340 — ベース処理の後、アクターのルートがあれば適用 (1.0) 行。
pub fn s015_340_update(
    actor: usize,
    base: &mut dyn FnMut(usize),
    root_of: &mut dyn FnMut(usize) -> usize,
    apply: &mut dyn FnMut(usize, f32),
) {
    base(actor);
    let root = root_of(actor);
    if root != 0 {
        apply(root, 1.0);
    }
}

// ---- S015:199 — 対象があれば対象設定し、キャスト呼び出し
// (0.0, a, b, 1.0, 0) を行う行。
pub fn s015_199_cast(
    target: Option<usize>,
    a: i32,
    b: i32,
    set_target: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(f32, i32, i32, f32, i32),
) {
    if let Some(t) = target {
        set_target(t);
        cast(0.0, a, b, 1.0, 0);
    }
}

// ---- S015:119 — 呪文の種別が 10 なら選択し、キャスト呼び出し
// (0.0, 0, immediate, 1.0, 偽) を行う行。
pub fn s015_119_cast(
    spell_type: i32,
    spell: usize,
    immediate: bool,
    select: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(f32, i32, bool, f32, bool),
) {
    if spell_type == 10 {
        select(spell);
        cast(0.0, 0, immediate, 1.0, false);
    }
}

// ---- S015:23 — 呪文の種別が 1 で対象があれば、選択設定とキャスト
// 呼び出し (0.0, 0, immediate, 1.0, 偽) を行う行。
pub fn s015_23_cast(
    spell_type: i32,
    has_target: bool,
    spell: usize,
    immediate: bool,
    set_selected: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(f32, i32, bool, f32, bool),
) {
    if spell_type == 1 && has_target {
        set_selected(spell);
        cast(0.0, 0, immediate, 1.0, false);
    }
}

// ---- S015:109 — テーブル結合（入力があればそのメンバ、無ければ 0）と
// キャスト呼び出し (0.0, 0, arg, 1.0, 0) の行。
pub fn s015_109_cast(
    this_id: usize,
    input_member: Option<usize>,
    arg: i32,
    bind: &mut dyn FnMut(usize, usize),
    cast: &mut dyn FnMut(f32, i32, i32, f32, i32),
) {
    bind(this_id, input_member.unwrap_or(0));
    cast(0.0, 0, arg, 1.0, 0);
}

// ---- S015:472 — 入力メンバの種別が 4 なら結合し、キャスト呼び出し
// (0.0, 0, context, 1.0, 0) を行う行。
pub fn s015_472_cast(
    member: usize,
    member_type: i32,
    context: i32,
    attach: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(f32, i32, i32, f32, i32),
) {
    if member_type == 4 {
        attach(member);
        cast(0.0, 0, context, 1.0, 0);
    }
}

// ---- S015:6 — ロード行: 内部処理の後、参照があれば解決結果で置換し、
// 参照があれば更新を呼び、最後に解決済みフラグを立てる。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x6 {
    pub ref58: usize,
    pub resolved5d: bool,
}
pub fn s015_6_load(
    obj: &mut S015x6,
    file: usize,
    inner: &mut dyn FnMut(usize),
    resolve: &mut dyn FnMut(u32) -> usize,
    cast: &mut dyn FnMut(usize) -> usize,
    upd: &mut dyn FnMut(),
) {
    inner(file);
    if obj.ref58 != 0 {
        obj.ref58 = cast(resolve(obj.ref58 as u32));
    }
    if obj.ref58 != 0 {
        upd();
    }
    obj.resolved5d = true;
}

// ---- S015:288 — 対象があれば、キーで補間評価した値を対象へ設定する行。
pub fn s015_288_update(
    target: Option<usize>,
    key: i32,
    time: f32,
    evaluate: &mut dyn FnMut(i32, f32) -> f32,
    set: &mut dyn FnMut(usize, f32),
) {
    if let Some(t) = target {
        let v = evaluate(key, time);
        set(t, v);
    }
}

// ---- S015:190 — ソースのテーブル取得結果があれば内部処理へ渡す行。
pub fn s015_190_update(source: usize, get: &mut dyn FnMut(usize) -> usize, inner: &mut dyn FnMut(usize)) {
    let got = get(source);
    if got != 0 {
        inner(got);
    }
}

// ---- S015:35 — 参照があれば変換し、変換先があればそのリスト後処理を呼ぶ行。
pub fn s015_35_update(
    ref_id: usize,
    convert: &mut dyn FnMut(usize) -> usize,
    cleanup: &mut dyn FnMut(usize),
) {
    if ref_id != 0 {
        let d = convert(ref_id);
        if d != 0 {
            cleanup(d);
        }
    }
}

// ---- S015:294 — バイトフィールドが非零なら、2つ前のベースへ転送する行。
// オフセット演算自体はポインタ同一性であり、ここではベース呼び出しの
// 有無と引数だけをモデル化する。
pub fn s015_294_forward(byte10: u8, x: i32, base_call: &mut dyn FnMut(i32)) {
    if byte10 != 0 {
        base_call(x);
    }
}

// ---- S015:84 — テーブル取得と検証を通れば外側オブジェクトを返し、
// そうでなければ 0 を返す行。
pub fn s015_84_outer(
    this_id: usize,
    get: &mut dyn FnMut(usize) -> usize,
    valid: &mut dyn FnMut(usize) -> bool,
    outer_of: &mut dyn FnMut(usize) -> usize,
) -> usize {
    let item = get(this_id);
    if item != 0 && valid(item) {
        return outer_of(this_id);
    }
    0
}

// ---- S015:138 — 初期化の後、対象をキャストできれば値を写す行。
// キャスト結果はハンドルとして受け、書き込みはセッタシームで行う。
pub fn s015_138_apply(
    value: i32,
    target: usize,
    init: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(usize) -> Option<usize>,
    set_value: &mut dyn FnMut(usize, i32),
) {
    init(target);
    if let Some(h) = cast(target) {
        set_value(h, value);
    }
}

// ---- S015:162 — 更新の後、対象をキャストできれば値を写す行。
pub fn s015_162_apply(
    value: i32,
    target: usize,
    upd: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(usize) -> Option<usize>,
    set_value: &mut dyn FnMut(usize, i32),
) {
    upd(target);
    if let Some(h) = cast(target) {
        set_value(h, value);
    }
}

// ---- S015:191 — 初期化の後、対象をキャストできれば値を写す行（別経路）。
pub fn s015_191_apply(
    value: i32,
    other: usize,
    init: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(usize) -> Option<usize>,
    set_value: &mut dyn FnMut(usize, i32),
) {
    init(other);
    if let Some(h) = cast(other) {
        set_value(h, value);
    }
}

// ---- S015:160 — 更新の後、対象をキャストできれば状態を写す行。
pub fn s015_160_apply(
    state: i32,
    other: usize,
    upd: &mut dyn FnMut(usize),
    cast: &mut dyn FnMut(usize) -> Option<usize>,
    set_state: &mut dyn FnMut(usize, i32),
) {
    upd(other);
    if let Some(h) = cast(other) {
        set_state(h, state);
    }
}

// ---- S015:114 — 読み込み行: ベース処理、状態フィールドの有無から
// 真偽を作って (1, 0) で読み、真なら保持先をロードする。
pub fn s015_114_load(
    has_field: bool,
    arg: usize,
    ev: &mut Events,
    base: &mut dyn FnMut(usize),
    read: &mut dyn FnMut(&mut Events, &mut bool, usize, i32),
    load_field: &mut dyn FnMut(usize),
) {
    base(arg);
    let mut active = has_field;
    read(ev, &mut active, 1, 0);
    if active {
        load_field(arg);
    }
}

// ---- S015:457 — 3値を新しいレコードへ詰めてリストへ追加する行。
pub fn s015_457_push(first: i32, second: i32, third: i32, push: &mut dyn FnMut((i32, i32, i32))) {
    let rec = (first, second, third);
    push(rec);
}

// ---- S015:301 — 部分実装: タイマーがあれば進め、仮想判定が偽で
// 残り時間が正でなければタイマーフィールドを 0 にする。
// トレース内の同名変数宣言により、最後の代入がフィールド宛かどうかは
// トレース単独では確定しないため部分扱い（STATUS 記録）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct S015x301 {
    pub timer: usize,
    pub timer_remaining: f32,
}
pub fn s015_301_tick(obj: &mut S015x301, dt: f32, tick: &mut dyn FnMut(usize, f32), alive: &mut dyn FnMut() -> bool) {
    if obj.timer != 0 {
        tick(obj.timer, dt);
        if !alive() && !(obj.timer_remaining > 0.0) {
            obj.timer = 0;
        }
    }
}

