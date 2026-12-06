//! プロセス／所有者まわりの条件分岐の下書き群（第2群）。

/// VA 00761530: 引数があり、その内部があれば登録を呼ぶ（二重ガード）。
pub fn call_nested_if(param: bool, inner: bool, mut call: impl FnMut()) {
    if param {
        if inner {
            call();
        }
    }
}

/// VA 007650c0: 親とセル条件が揃えば、プロセス状態で Disable／Destroy を分ける。
pub fn parent_cell_cleanup(
    has_parent: bool,
    cell_ok: bool,
    proc_field_nonzero: bool,
    mut disable: impl FnMut(),
    mut destroy: impl FnMut(),
) -> bool {
    let mut result = true;
    if has_parent && cell_ok {
        if proc_field_nonzero {
            disable();
        } else {
            destroy();
            result = false;
        }
    }
    result
}

/// VA 00764f70: 子とその照会結果があれば 2 呼び出しを行い真を返す。
pub fn child_controller_cleanup(
    child: bool,
    controller: bool,
    mut call_a: impl FnMut(),
    mut call_b: impl FnMut(),
) -> bool {
    let mut result = false;
    if child {
        if controller {
            call_a();
            call_b();
            result = true;
        }
    }
    result
}

/// VA 00765910: フラグ 0x20 で 4 呼び出し、常に基礎処理、プロセスがあれば通知。
pub fn flagged_update(
    flags: u32,
    mut seq: impl FnMut(&str),
    has_proc: bool,
) {
    if flags & 0x20 != 0 {
        seq("a");
        seq("b");
        seq("c");
        seq("d");
    }
    seq("base");
    if has_proc {
        seq("changed");
    }
}

/// VA 00765e10: 2 条件とプロセス有効が全て揃えば真。
pub fn process_enabled(a: bool, has_proc: bool, enabled: bool) -> bool {
    if a && has_proc && enabled {
        return true;
    }
    false
}

/// VA 00765ff0: プロセスの 2 メソッドを順に呼ぶ（引数は第1のみ）。
pub fn process_two_calls(mut first: impl FnMut(), mut second: impl FnMut()) {
    first();
    second();
}

/// VA 00765600: レベル取得（無ければ 0xff）→2 呼び出し→あれば仮想呼び出し。
pub fn level_and_calls(
    level: Option<i32>,
    mut call_a: impl FnMut(i32),
    mut call_b: impl FnMut(),
    mut call_c: impl FnMut(),
) {
    let lv = level.unwrap_or(0xff);
    call_a(lv);
    call_b();
    if level.is_some() {
        call_c();
    }
}

/// VA 007658e0: 基礎呼び出しの後、内部があれば仮想呼び出し。
pub fn base_then_inner(
    mut base: impl FnMut(),
    has_inner: bool,
    mut inner: impl FnMut(),
) {
    base();
    if has_inner {
        inner();
    }
}

/// VA 00766040: 出力へ自分を書き、親の解決結果があればそれ、無ければ自分を返す。
pub fn self_or_parent<T: Copy>(parent_resolved: Option<T>, this: T, out: &mut T) -> T {
    *out = this;
    if let Some(p) = parent_resolved {
        return p;
    }
    this
}

/// VA 00766920: 照会結果を保持しつつ、子があれば片付けを呼んで結果を返す。
pub fn query_and_clear_child(query: bool, has_child: bool, mut clear: impl FnMut()) -> bool {
    let result = query;
    if has_child {
        clear();
    }
    result
}

/// VA 00766b00: 内部→その解決、の二段でハンドルを作る。途中で切れれば 0 ハンドル。
pub fn handle_chain(inner: Option<Option<i32>>) -> i32 {
    let t = match inner {
        Some(v) => v,
        None => None,
    };
    match t {
        Some(v) => v,
        None => 0,
    }
}

/// VA 00766b50: 解決先があれば on/off でフラグ bit 0x800 を立て／落とす。
pub fn toggle_flag800(target: Option<&mut u32>, on: bool) {
    if let Some(t) = target {
        if on {
            *t |= 0x800;
        } else {
            *t &= !0x800u32;
        }
    }
}

/// VA 00766ef0: 対象の種別が 0x1c なら 1、それ以外は 0。
pub fn kind_is_1c(resolved_kind: Option<u8>) -> i8 {
    if let Some(k) = resolved_kind {
        if k == 0x1c {
            return 1;
        }
    }
    0
}

/// VA 0076e1d0 の前提となる VA 0076e180 は small 側。
/// VA 007640c0: 基礎処理の後、フラグ 0x100000 で追加処理。
pub fn ai_flag_extra(flags: u32, mut base: impl FnMut(), mut extra: impl FnMut()) {
    base();
    if flags & 0x100000 != 0 {
        extra();
    }
}

/// VA 00764d50: オブジェクト初期化フィールド群（トレースの代入順）。
#[derive(Default, PartialEq, Debug)]
pub struct InitFields {
    pub f64: i32,
    pub f60: i32,
    pub f68: i32,
    pub f74: u8,
    pub f75: u8,
    pub f76: u8,
    pub f7c: u8,
    pub f7d: u8,
    pub f77: u8,
    pub f78: u8,
    pub f7e: u8,
    pub f79: u8,
    pub f7a: u8,
    pub f7f: u8,
    pub f70: f32,
    pub f7b: u8,
}

/// VA 00764d50 本体: 基礎初期化の後、トレース順にフィールドを埋める。
pub fn init_object_fields() -> InitFields {
    let mut s = InitFields::default();
    s.f64 = 0;
    s.f60 = 0;
    s.f68 = 0;
    s.f74 = 1;
    s.f75 = 0;
    s.f76 = 0;
    s.f7c = 255;
    s.f7d = 0;
    s.f77 = 1;
    s.f78 = 1;
    s.f7e = 1;
    s.f79 = 0;
    s.f7a = 0;
    s.f7f = 0;
    s.f70 = 0.0;
    s.f7b = 0;
    s
}

/// VA 0076d250: 転送値＋角度を通して正規化して返す。
pub fn angle_normalized(base: f32, angle: f32, normalize: impl Fn(f32) -> f32) -> f32 {
    let mut result = base;
    result += angle;
    result = normalize(result);
    result
}

/// VA 0076cf30: キャッシュが無ければ 0。条件で再構築してフラグを落とし、キャッシュを返す。
pub fn cached_buffer(
    cache: &mut Option<i32>,
    flag: &mut bool,
    valid: bool,
    mut rebuild: impl FnMut(),
) -> Option<i32> {
    if cache.is_none() {
        return None;
    }
    if *flag || !valid {
        rebuild();
        *flag = false;
    }
    *cache
}

/// VA 007752e0: 判定が真なら後処理をして結果を返す。
pub fn check_then_post(check: bool, mut post: impl FnMut()) -> bool {
    let r = check;
    if r {
        post();
    }
    r
}

/// VA 007706c0: リストが取得できれば真。取得物は常に破棄する。
pub fn list_exists(list: Option<usize>, mut dispose: impl FnMut(Option<usize>)) -> bool {
    let mut result = false;
    if list.is_some() {
        result = true;
    }
    dispose(list);
    result
}

/// VA 00770820: 大域が未完了なら内部処理、その後フラグを立てて 2 呼び出し。
pub fn ensure_and_flag(
    done: bool,
    flag: &mut bool,
    mut ensure: impl FnMut(),
    mut call_a: impl FnMut(),
    mut call_b: impl FnMut(),
) {
    if !done {
        ensure();
    }
    *flag = true;
    call_a();
    call_b();
}

/// VA 0076d1a0: フラグ無しで大域があればその値を out へ、無ければ計算して out を返す。
pub fn out_value(flag: bool, global: Option<[f32; 3]>, compute: impl Fn() -> [f32; 3]) -> [f32; 3] {
    if !flag {
        if let Some(g) = global {
            return g;
        }
    }
    compute()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn t_parent_cleanup() {
        use std::cell::Cell;
        let dis = Cell::new(0);
        let des = Cell::new(0);
        let r = parent_cell_cleanup(true, true, false, || dis.set(dis.get() + 1), || des.set(des.get() + 1));
        assert!(!r);
        assert_eq!(des.get(), 1);
        assert_eq!(dis.get(), 0);
        let r2 = parent_cell_cleanup(true, true, true, || dis.set(dis.get() + 1), || des.set(des.get() + 1));
        assert!(r2);
        assert_eq!(dis.get(), 1);
        let r3 = parent_cell_cleanup(false, true, false, || dis.set(dis.get() + 1), || des.set(des.get() + 1));
        assert!(r3);
        assert_eq!(des.get(), 1);
    }

    #[test]
    fn t_flagged_update() {
        let mut log = Vec::new();
        flagged_update(0x20, |s| log.push(s.to_string()), true);
        assert_eq!(log, vec!["a".to_string(), "b".to_string(), "c".to_string(), "d".to_string(), "base".to_string(), "changed".to_string()]);
        let mut log2 = Vec::new();
        flagged_update(0, |s| log2.push(s.to_string()), false);
        assert_eq!(log2, vec!["base".to_string()]);
    }

    #[test]
    fn t_init_fields() {
        let s = init_object_fields();
        assert_eq!(s.f74, 1);
        assert_eq!(s.f7c, 255);
        assert_eq!(s.f77, 1);
        assert_eq!(s.f70, 0.0);
    }

    #[test]
    fn t_handle_chain() {
        assert_eq!(handle_chain(None), 0);
        assert_eq!(handle_chain(Some(None)), 0);
        assert_eq!(handle_chain(Some(Some(7))), 7);
    }

    #[test]
    fn t_toggle800() {
        let mut v = 0u32;
        toggle_flag800(Some(&mut v), true);
        assert_eq!(v, 0x800);
        toggle_flag800(Some(&mut v), false);
        assert_eq!(v, 0);
    }

    #[test]
    fn t_cached() {
        let mut cache = Some(3i32);
        let mut flag = true;
        let mut runs = 0;
        let r = cached_buffer(&mut cache, &mut flag, true, || runs += 1);
        assert_eq!(r, Some(3));
        assert_eq!(runs, 1);
        assert!(!flag);
        let mut none: Option<i32> = None;
        assert_eq!(cached_buffer(&mut none, &mut flag, true, || runs += 1), None);
    }
}
