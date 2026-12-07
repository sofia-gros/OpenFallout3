//! 第1群: 最優先行 (保留マネージャ呼出を含む検索行) と小規模な委譲・
//! 判定・切替行。正典本文の行範囲は行ごとメモに記載。

/// 8 本の引数スロット (0 = 空ポインタ相当)。
pub type Slots = [usize; 8];

/// 抽出が失敗するか対象オブジェクトが無ければ false。
/// 保留マネージャがあればそのアクション worker を呼ぶ (この呼出の欠落が
/// 従前下書きの不一致理由)。次に対象の第1検索、第2検索、コントローラ
/// 検索 (0, 第1キー, 第2キー, 対象) の順で対象を探し、見つかれば通知
/// worker とプレイヤーの対象設定 worker (0, 対象) を順に呼ぶ。最後に
/// プレイヤーの変更フラグへ 1 を書く (対象の有無によらない)。true を返す。
pub fn lookup_target_and_notify_player(
args: &Slots,
extract: &mut dyn FnMut(&Slots, &mut Option<usize>, &mut u32, &mut u32) -> bool,
pending_manager: Option<usize>,
pending_action: &mut dyn FnMut(usize),
search_first: &mut dyn FnMut(usize, u32, u32) -> Option<usize>,
search_second: &mut dyn FnMut(usize, u32, u32) -> Option<usize>,
search_controller: &mut dyn FnMut(i32, u32, u32, usize) -> Option<usize>,
notify: &mut dyn FnMut(),
player_set_target: &mut dyn FnMut(i32, usize),
player_changed: &mut u8,
) -> bool {
let mut object: Option<usize> = None;
let mut first: u32 = 0;
let mut second: u32 = 0;
if!extract(args, &mut object, &mut first, &mut second) {
return false;
}
let object = match object {
None => return false,
Some(object) => object,
};
if let Some(manager) = pending_manager {
pending_action(manager);
}
let mut target = search_first(object, first, second);
if target.is_none() {
target = search_second(object, first, second);
}
if target.is_none() {
target = search_controller(0, first, second, object);
}
if let Some(target) = target {
notify();
player_set_target(0, target);
}
*player_changed = 1;
true
}

/// 結果へ 0.0 を書き、対象とイベントリストの両方があり、イベント判定
/// worker が (0, 0x100000) で真なら結果へ 1.0 を書く。常時 true。
pub fn event_list_flag_result(
this_present: bool,
event_list: Option<usize>,
check: &mut dyn FnMut(usize, usize, u32) -> bool,
result: &mut f64,
) -> bool {
*result = 0.0;
if this_present {
if let Some(list) = event_list {
if check(list, 0, 0x100000) {
*result = 1.0;
}
}
}
true
}

/// 評価 worker (対象, 0, 0, 結果) の戻り値をそのまま返し、デバッグ
/// フラグ時は結果をログ出力する。
pub fn evaluate_and_log_result_value(
target: usize,
evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64) -> bool,
result: &mut f64,
tls_debug: bool,
log: &mut dyn FnMut(f64),
) -> bool {
let returned = evaluate(target, 0, 0, result);
if tls_debug {
log(*result);
}
returned
}

/// 別評価 worker (対象, 0, 0, 結果) の戻り値を返し、デバッグフラグ時は
/// 結果をログ出力する (上の行とは別の worker・別の書式の組)。
pub fn evaluate_lava_and_log(
target: usize,
evaluate: &mut dyn FnMut(usize, u32, u32, &mut f64) -> bool,
result: &mut f64,
tls_debug: bool,
log: &mut dyn FnMut(f64),
) -> bool {
let returned = evaluate(target, 0, 0, result);
if tls_debug {
log(*result);
}
returned
}

/// 評価 worker (対象, 0, 0, 結果) を無条件に呼び (戻り値は捨てる)、
/// デバッグフラグ時は結果をログ出力する。常時 true。
pub fn evaluate_anim_action_and_log(
target: usize,
evaluate: &mut dyn FnMut(usize, i32, i32, &mut f64),
result: &mut f64,
tls_debug: bool,
log: &mut dyn FnMut(f64),
) -> bool {
evaluate(target, 0, 0, result);
if tls_debug {
log(*result);
}
true
}

/// 大域フラグを XOR 1 で反転し、レンダラのフィールドへそのフィールド
/// 自身の旧値の否定を書き、デバッグ条件が真なら新しい値をログ出力
/// する。常時 true。
pub fn toggle_wireframe_flag(
flag: &mut bool,
renderer_field: &mut bool,
debug_condition: bool,
log: &mut dyn FnMut(bool),
) -> bool {
*flag ^= true;
*renderer_field =!*renderer_field;
if debug_condition {
log(*flag);
}
true
}

/// オブジェクトがあれば値設定 worker へ値を渡し、続けてテーブル 50 番
/// の worker を引数 1 で呼ぶ。戻り値なし。
pub fn set_value_and_notify_slot(
object: Option<usize>,
value: f32,
set_value: &mut dyn FnMut(usize, f32),
notify: &mut dyn FnMut(usize, i32),
) {
if let Some(object) = object {
set_value(object, value);
notify(object, 1);
}
}

/// オブジェクトがあり、その述語 worker が真なら解放 worker を呼ぶ。
/// 常時 true。
pub fn release_object_if_predicate(
object: Option<usize>,
predicate: &mut dyn FnMut(usize) -> bool,
release: &mut dyn FnMut(usize),
) -> bool {
if let Some(object) = object {
if predicate(object) {
release(object);
}
}
true
}

/// 値 (uint、初期値 0) を抽出し (失敗時 false)、オブジェクトがあり
/// その適格判定 worker が真なら設定 worker へ (値!= 0) を渡す。
/// 抽出成功時は常時 true。
pub fn apply_eligible_setting(
args: &Slots,
extract: &mut dyn FnMut(&Slots, &mut u32) -> bool,
object: Option<usize>,
eligible: &mut dyn FnMut(usize) -> bool,
apply: &mut dyn FnMut(usize, bool),
) -> bool {
let mut value: u32 = 0;
if !extract(args, &mut value) {
return false;
}
if let Some(object) = object {
if eligible(object) {
apply(object, value != 0);
}
}
true
}

/// オブジェクトがあり、そのテーブル 100 番の判定 worker が真なら
/// 実行 worker を呼ぶ。常時 true。
pub fn run_object_action_if_allowed(
object: Option<usize>,
allowed: &mut dyn FnMut(usize) -> bool,
run: &mut dyn FnMut(usize),
) -> bool {
if let Some(object) = object {
if allowed(object) {
run(object);
}
}
true
}

/// 抽出 (モード, オブジェクト) が成功し、対象があり、その有効判定が
/// 真で、オブジェクトもある場合のみ: モード 1 なら設定 worker
/// (対象, オブジェクト)、モード 0 なら解除 worker (対象) を呼び true。
/// それ以外は false。条件評価は正典の短絡順序どおり: 抽出→対象の
/// 有無→有効判定 worker 呼出→オブジェクトの有無 (有効判定はオブ
/// ジェクト確認より先に呼ばれる)。
pub fn apply_codex_mode(
args: &Slots,
extract: &mut dyn FnMut(&Slots, &mut i32, &mut Option<usize>) -> bool,
actor: Option<usize>,
valid: &mut dyn FnMut(usize) -> bool,
set_mode: &mut dyn FnMut(usize, usize),
clear_mode: &mut dyn FnMut(usize),
) -> bool {
let mut mode: i32 = 0;
let mut object: Option<usize> = None;
if !extract(args, &mut mode, &mut object) {
return false;
}
let actor = match actor {
Some(actor) => actor,
None => return false,
};
if !valid(actor) {
return false;
}
let object = match object {
Some(object) => object,
None => return false,
};
if mode == 1 {
set_mode(actor, object);
} else if mode == 0 {
clear_mode(actor);
}
true
}

/// INI 集合と環境設定集合の両方へ、それぞれファイル名を渡して再読込
/// worker を呼ぶ。常時 true。
pub fn reload_setting_collections(
ini_name: &str,
ini_reset: &mut dyn FnMut(&str),
prefs_name: &str,
prefs_reset: &mut dyn FnMut(&str),
) -> bool {
ini_reset(ini_name);
prefs_reset(prefs_name);
true
}

/// float 値を抽出し、対象があれば現在値 (float getter) を加え、上限
/// 定数より大きければ上限へ、下限定数より小さければ下限へ丸めて
/// (上限判定が先、else-if) 値設定 worker へ渡し、テーブル通知 worker
/// を引数 1 で呼ぶ。抽出失敗時は false。
pub fn adjust_float_value_with_clamp(
args: &Slots,
extract: &mut dyn FnMut(&Slots, &mut f32) -> bool,
object: Option<usize>,
current: &mut dyn FnMut(usize) -> f32,
upper: f32,
lower: f32,
set_value: &mut dyn FnMut(usize, f32),
notify: &mut dyn FnMut(usize, i32),
) -> bool {
let mut value: f32 = 0.0;
if!extract(args, &mut value) {
return false;
}
if let Some(object) = object {
value += current(object);
if upper < value {
value = upper;
} else if value < lower {
value = lower;
}
set_value(object, value);
notify(object, 1);
}
true
}

/// 抽出 (属性インデックス uint, 量 int) が成功し、インデックスが
/// 5 以上 11 以下なら、プレイヤーの現在値 getter で値を読み、量を
/// 加えて設定 worker (インデックス, 合計) を呼ぶ。常時 true
/// (抽出失敗時のみ false)。
pub fn add_player_attribute_amount(
args: &Slots,
extract: &mut dyn FnMut(&Slots, &mut u32, &mut i32) -> bool,
get_value: &mut dyn FnMut(u32) -> i32,
set_value: &mut dyn FnMut(u32, i32),
) -> bool {
let mut attribute: u32 = 0;
let mut amount: i32 = 0;
if!extract(args, &mut attribute, &mut amount) {
return false;
}
if (5..=11).contains(&attribute) {
let value = get_value(attribute);
set_value(attribute, value + amount);
}
true
}

/// 対象をアクタへ変換できれば、その処理状態の武器を取得し、武器が
/// あればその数値 worker (0) の結果を書式付きでログ出力し、無ければ
/// 名前付きの無武器メッセージをログ出力する。変換できなければ false、
/// それ以外は true。
pub fn log_weapon_condition_or_absence(
actor: Option<usize>,
weapon: &mut dyn FnMut(usize) -> Option<usize>,
weapon_value: &mut dyn FnMut(usize, i32) -> f32,
actor_name: &mut dyn FnMut(usize) -> String,
log_value: &mut dyn FnMut(f32),
log_no_weapon: &mut dyn FnMut(&str),
) -> bool {
let mut result = true;
match actor {
Some(actor) => match weapon(actor) {
Some(weapon) => log_value(weapon_value(weapon, 0)),
None => {
let name = actor_name(actor);
log_no_weapon(&name);
}
},
None => result = false,
}
result
}

/// 出力先構造を抽出する。抽出に失敗しても true を返す (false 分岐は
/// 無い)。デバッグ表示が無く第1フィールドが 0 なら注意文をログ出力
/// して true。デバッグ表示があり第1フィールドが 0 なら、大域管理
/// オブジェクトが無ければ生成 worker を呼び、その現在エントリを
/// 使う。そうでなければ抽出先そのものを使う。対象が無ければ大域
/// プレイヤーを対象とし、大域管理オブジェクトが無ければ生成 worker
/// を呼び、表示 worker (エントリ, 対象) を呼ぶ。常時 true。
#[allow(clippy::too_many_arguments)]
pub fn show_debug_page(
    args: &Slots,
    extract: &mut dyn FnMut(&Slots, &mut usize) -> bool,
    debug_showing: &mut dyn FnMut() -> bool,
    manager: &mut dyn FnMut() -> Option<usize>,
    create_manager: &mut dyn FnMut(),
    current_entry: &mut dyn FnMut(usize) -> usize,
    target: Option<usize>,
    player: usize,
    log: &mut dyn FnMut(),
    show: &mut dyn FnMut(usize, usize),
) -> bool {
    let mut out: usize = 0;
    if !extract(args, &mut out) {
        return true;
    }
    if !debug_showing() && out == 0 {
        log();
        return true;
    }
    let entry;
    if debug_showing() && out == 0 {
        if manager().is_none() {
            create_manager();
        }
        entry = current_entry(manager().unwrap_or(0));
    } else {
        entry = out;
    }
    let target = target.unwrap_or(player);
    if manager().is_none() {
        create_manager();
    }
    show(entry, target);
    true
}

#[cfg(test)]
mod tests {
use super::*;

#[test]
fn priority_row_calls_pending_manager_and_sets_changed_without_target() {
let mut changed = 0u8;
let calls = std::cell::RefCell::new(Vec::new());
let ok = lookup_target_and_notify_player(
&[0; 8],
&mut |_, o, f, s| {
*o = Some(7);
*f = 1;
*s = 2;
true
},
Some(9),
&mut |m| {
assert_eq!(m, 9);
calls.borrow_mut().push("pending");
},
&mut |_, _, _| None,
&mut |_, _, _| None,
&mut |_, _, _, _| None,
&mut || calls.borrow_mut().push("notify"),
&mut |_, _| calls.borrow_mut().push("player"),
&mut changed,
);
assert!(ok);
assert_eq!(*calls.borrow(), vec!["pending"]);
assert_eq!(changed, 1);
}

#[test]
fn priority_row_no_object_returns_false_and_skips_pending() {
let mut changed = 0u8;
let mut pending_called = false;
let ok = lookup_target_and_notify_player(
&[0; 8],
&mut |_, o, _, _| {
*o = None;
true
},
Some(9),
&mut |_| pending_called = true,
&mut |_, _, _| None,
&mut |_, _, _| None,
&mut |_, _, _, _| None,
&mut || {},
&mut |_, _| {},
&mut changed,
);
assert!(!ok);
assert!(!pending_called);
assert_eq!(changed, 0);
}

#[test]
fn priority_row_second_search_hit_notifies_then_player() {
let mut changed = 0u8;
let order = std::cell::RefCell::new(Vec::new());
let ok = lookup_target_and_notify_player(
&[0; 8],
&mut |_, o, f, s| {
*o = Some(3);
*f = 4;
*s = 5;
true
},
None,
&mut |_| order.borrow_mut().push(0),
&mut |_, _, _| None,
&mut |_, a, b| {
assert_eq!((a, b), (4, 5));
Some(8)
},
&mut |_, _, _, _| None,
&mut || order.borrow_mut().push(1),
&mut |z, t| {
assert_eq!((z, t), (0, 8));
order.borrow_mut().push(2);
},
&mut changed,
);
assert!(ok);
assert_eq!(*order.borrow(), vec![1, 2]);
}

#[test]
fn clamp_prefers_upper_branch() {
let mut stored = 0.0f32;
let ok = adjust_float_value_with_clamp(
&[0; 8],
&mut |_, v| {
*v = 10.0;
true
},
Some(1),
&mut |_| 5.0,
12.0,
20.0,
&mut |_, v| stored = v,
&mut |_, _| {},
);
assert!(ok);
assert_eq!(stored, 12.0);
}

#[test]
fn attribute_range_gate() {
let mut set: Vec<(u32, i32)> = Vec::new();
assert!(add_player_attribute_amount(
&[0; 8],
&mut |_, a, m| {
*a = 4;
*m = 3;
true
},
&mut |_| 10,
&mut |a, v| set.push((a, v)),
));
assert!(set.is_empty());
assert!(add_player_attribute_amount(
&[0; 8],
&mut |_, a, m| {
*a = 11;
*m = 3;
true
},
&mut |_| 10,
&mut |a, v| set.push((a, v)),
));
assert_eq!(set, vec![(11, 13)]);
}

#[test]
fn wireframe_field_negates_its_own_old_value() {
// フラグとフィールドが補完関係にない初期状態で、正典は旧フィールド
// 自身の否定を書く (反転後フラグの否定ではない)。
let mut flag = false;
let mut field = false;
assert!(toggle_wireframe_flag(&mut flag, &mut field, false, &mut |_| {}));
assert!(flag);
assert!(field);
let mut flag2 = true;
let mut field2 = true;
assert!(toggle_wireframe_flag(&mut flag2, &mut field2, false, &mut |_| {}));
assert!(!flag2);
assert!(!field2);
}

#[test]
fn codex_valid_called_before_object_check() {
// オブジェクトが無くても有効判定 worker は呼ばれる (正典の短絡順序)。
let mut valid_calls = 0;
let ok = apply_codex_mode(
&[0; 8],
&mut |_, m, o| {
*m = 1;
*o = None;
true
},
Some(6),
&mut |_| {
valid_calls += 1;
true
},
&mut |_, _| {},
&mut |_| {},
);
assert!(!ok);
assert_eq!(valid_calls, 1);
// 対象が無ければ有効判定は呼ばれない。
let mut valid_calls2 = 0;
let ok2 = apply_codex_mode(
&[0; 8],
&mut |_, m, o| {
*m = 1;
*o = Some(5);
true
},
None,
&mut |_| {
valid_calls2 += 1;
true
},
&mut |_, _| {},
&mut |_| {},
);
assert!(!ok2);
assert_eq!(valid_calls2, 0);
}

#[test]
fn eligible_extract_failure_returns_false() {
let mut applied = false;
let ok = apply_eligible_setting(
&[0; 8],
&mut |_, _| false,
Some(3),
&mut |_| true,
&mut |_, _| applied = true,
);
assert!(!ok);
assert!(!applied);
let mut applied_value: Option<bool> = None;
let ok2 = apply_eligible_setting(
&[0; 8],
&mut |_, v| {
*v = 7;
true
},
Some(3),
&mut |_| true,
&mut |_, b| applied_value = Some(b),
);
assert!(ok2);
assert_eq!(applied_value, Some(true));
}

#[test]
fn codex_mode_zero_clears_and_other_mode_still_true() {
let mut cleared = 0;
let ok = apply_codex_mode(
&[0; 8],
&mut |_, m, o| {
*m = 2;
*o = Some(5);
true
},
Some(6),
&mut |_| true,
&mut |_, _| {},
&mut |_| cleared += 1,
);
assert!(ok);
assert_eq!(cleared, 0);
}
}
