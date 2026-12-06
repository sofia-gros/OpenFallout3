//! B112 行グループ D（台帳 G019、アドレス 0x0074axxx–0x0075cxxx 帯の残り）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::{global_free, Events};


// ---- G019:67 — グローバル群から value と packed を組み立てる行。
// packed = (((g_b0 << 4) | g_e4) << 9) | g_b4。その値を引数にシーム呼び出し。
pub fn row67_pack_globals(
    g_ac: i32,
    g_b0: i32,
    g_e4: i32,
    g_b4: i32,
    sink: &mut dyn FnMut(i32),
) -> (i32, i32) {
    let value = g_ac;
    let packed = (((g_b0 << 4) | g_e4) << 9) | g_b4;
    sink(packed);
    (value, packed)
}

// ---- G019:82 — プロセスチェックが偽なら値計算シームの結果を保持し、
// 真なら target のリセットシーム。戻り値はトレースに無いため partial:
// チェック偽経路で計算した値を返す形に分離する。
pub fn row82_check_or_value(
    check: &mut dyn FnMut() -> bool,
    compute_value: &mut dyn FnMut() -> f32,
    events: &mut Events,
) -> Option<f32> {
    if !check() {
        let value = compute_value();
        return Some(value);
    }
    events.record0("target.reset(0)");
    None
}

// ---- G019:107 — t があれば参照カウントシーム(真)を呼び、target スロットと
// テーブル状態の target へ同じ t を入れる。
pub fn row107_set_target(
    target_slot: &mut Option<usize>,
    events: &mut Events,
    t: Option<usize>,
) {
    if let Some(t) = t {
        events.record(format!("target.addref:{t},true"));
        *target_slot = Some(t);
        events.record(format!("table.state.target={t}"));
    }
}

// ---- G019:194 — 保持オブジェクトが対象と違えば状態をゼロクリアして解放し、
// 最後に対象を保持する。対象と同一なら即 return。
pub struct Holder194 {
    pub object_1c0: Option<usize>,
    pub state_1c4: [u8; 8],
}
pub fn row194_replace_object(obj: &mut Holder194, object: Option<usize>, events: &mut Events) {
    if let Some(cur) = obj.object_1c0 {
        if Some(cur) == object {
            return;
        }
        obj.state_1c4 = [0; 8];
        events.record(format!("release_object:{cur}"));
    }
    obj.object_1c0 = object;
}

// ---- G019:231 — animation があれば旧値を解放系シームで処理してから
// 新しい value を入れる。無い場合はトレース上代入が示されないため partial。
pub struct AnimHolder {
    pub animation: Option<usize>,
}
pub fn row231_set_animation(obj: &mut AnimHolder, value: Option<usize>, events: &mut Events) {
    if let Some(prev) = obj.animation {
        events.record(format!("anim.teardown:{prev}"));
        global_free(events, "anim_prev");
        obj.animation = value;
    }
}

// ---- G019:220 — target の照合シームが偽なら clear(-1) して false、
// 真なら assign シームを呼んで true。
pub fn row220_assign_if_matches(
    value: usize,
    data: usize,
    matches: &mut dyn FnMut(usize, usize) -> bool,
    events: &mut Events,
) -> bool {
    if !matches(value, data) {
        events.record0("clear(-1)");
        return false;
    }
    events.record(format!("assign:{value}"));
    true
}

// ---- G019:180 — パッケージが無ければスロット2つ、あれば対象解決シーム、
// 登録シーム、スロット49c の順。
pub fn row180_package_target(
    package: Option<usize>,
    events: &mut Events,
    resolve: &mut dyn FnMut(usize) -> usize,
) {
    match package {
        None => {
            events.record0("slot210()");
            events.record0("slot12c(0)");
        }
        Some(p) => {
            let target = resolve(p);
            events.record(format!("package.register:{p},{target}"));
            events.record0("slot49c()");
        }
    }
}

// ---- G019:42 — holder の actor があれば値を設定し、flag219 を偽、
// value が偽なら flag220 を真にし、最後に listener へ通知する。
pub fn row42_task_apply(
    actor: Option<usize>,
    value: bool,
    events: &mut Events,
) {
    if actor.is_some() {
        events.record(format!("actor.SetValue:{value}"));
        events.record0("actor.SetFlag219(false)");
        if !value {
            events.record0("actor.SetFlag220(true)");
        }
    }
    events.record0("listener.Notify(holder)");
}

// ---- G019:53 — マネージャから ctx を引き、receiver のスロット8の結果と
// a、b、volatile 化した c を ctx シームへ渡す。
pub fn row53_dispatch(
    ctx: usize,
    receiver_slot8: &mut dyn FnMut(i32) -> usize,
    a: i32,
    b: i32,
    c: i32,
    events: &mut Events,
) {
    let vb = b;
    let vc = c; // *(volatile int*)&c — 値そのものは変わらない
    let r = receiver_slot8(a);
    events.record(format!("ctx.dispatch:{ctx},{r},{a},{vb},{vc}"));
}

// ---- G019:63 — 属性テーブル[id] のフラグ8が偽で id==0x10 のときだけ、
// 計算シームの結果を mods シームへ (0x10, result, 0) で渡す。
pub fn row63_attribute_mod(
    id: i32,
    flag8: bool,
    compute: &mut dyn FnMut() -> f32,
    events: &mut Events,
) {
    if !flag8 && id == 0x10 {
        let result = compute();
        events.record(format!("mods.apply:16,{result},0"));
    }
}

// ---- G019:85 — 所有者チェーンを引き、セルフラグ bit5 が偽で自セルと
// 異なればスロット075へセルを渡す。
pub fn row85_visit_cell(
    owner_cell: Option<(u32, usize)>, // (cell flags, cell id)
    self_cell: usize,
    events: &mut Events,
) {
    if let Some((flags, cell)) = owner_cell {
        if ((flags >> 5) & 1) == 0 && cell != self_cell {
            events.record(format!("slot075:{cell}"));
        }
    }
}

// ---- G019:164 — qo を対象型として扱い flag を b135 へ。qo があり、
// グローバル単体と違い、flag が真なら m の v8 でスロット3e4、最後に更新シーム。
pub fn row164_flag_and_update(
    qo: Option<usize>,
    global_singleton: usize,
    flag: bool,
    m_v8: Option<usize>,
    field_b135: &mut bool,
    events: &mut Events,
) {
    *field_b135 = flag;
    if let Some(q) = qo {
        if q != global_singleton && flag {
            if let Some(v8) = m_v8 {
                events.record(format!("target.slot3e4:{v8},0"));
            }
        }
        events.record0("target.update");
    }
}

// ---- G019:157 — 一時停止中なら即 return。node40 があり index>=0 なら
// スロット呼び出し後に index=-1。node140 がありグローバルフラグ bit1 が
// 偽ならそのスロットも呼ぶ。
pub struct Row157 {
    pub index_1a8: i32,
}
pub fn row157_release_nodes(
    obj: &mut Row157,
    paused: bool,
    node40: Option<usize>,
    node140: Option<(usize, i32)>,
    global_flag_bit1: bool,
    events: &mut Events,
) {
    if paused {
        return;
    }
    if let Some(n) = node40 {
        if obj.index_1a8 >= 0 {
            events.record(format!("node.slot:{n},{},0", obj.index_1a8));
            obj.index_1a8 = -1;
        }
    }
    if let Some((n, idx)) = node140 {
        if !global_flag_bit1 {
            events.record(format!("node.slot:{n},{idx},0"));
        }
    }
}

