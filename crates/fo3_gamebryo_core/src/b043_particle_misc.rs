//! B043: 粒子まわりの小さな生成・代入・キュー処理（台帳 G033 行群）。

/// 0x2c バイトの小オブジェクト（生成ファクトリ対象）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SmallParticleObject {
    /// 浮動フィールド1（初期値 0）。
    pub f_a: f32,
    /// 浮動フィールド2（初期値 0）。
    pub f_b: f32,
    /// 浮動フィールド3（初期値 0）。
    pub f_c: f32,
    /// 整数フィールド1（初期値 0）。
    pub w_a: u16,
    /// 整数フィールド2（初期値 0）。
    pub w_b: u16,
}

/// 小オブジェクトの生成: 確保シームが成功すれば全フィールドを 0 で初期化して返す。
pub fn create_small_particle_object(allocated: bool) -> Option<SmallParticleObject> {
    if allocated {
        Some(SmallParticleObject {
            f_a: 0.0,
            f_b: 0.0,
            f_c: 0.0,
            w_a: 0,
            w_b: 0,
        })
    } else {
        None
    }
}

/// 補間フィールド保持オブジェクト。
#[derive(Clone, Copy, Debug, Default)]
pub struct InterpFieldHolder {
    /// オフセット 0x7c のフィールド（初期値 0）。
    pub field_7c: u32,
}

impl InterpFieldHolder {
    /// 生成: フィールドを 0 で初期化する。
    pub fn new() -> Self {
        Self { field_7c: 0 }
    }
}

/// 真偽補間への値の受け渡し。
///
/// 対象が真偽補間型でなければ何もしない（原典では null 参照になる箇所は
/// 未定義動作として対象外とし、ガードする）。
/// 戻り値: 受け渡しが行われたか。
pub fn assign_bool_interp(
    target_is_bool_interp: Option<&mut dyn FnMut(bool)>,
    get_value: &mut dyn FnMut() -> bool,
) -> bool {
    match target_is_bool_interp {
        Some(setter) => {
            let value = get_value();
            setter(value);
            true
        }
        None => false,
    }
}

/// 型チェック済みオブジェクトへの値の受け渡し。
///
/// 種別が一致しなければ対象は無効になり、その場合は未定義動作として対象外（ガード）。
/// 戻り値: 受け渡しが行われたか。
pub fn assign_value_to_typed_object(
    kind_matches: bool,
    target: Option<&mut dyn FnMut(f32)>,
    get_value: &mut dyn FnMut() -> f32,
) -> bool {
    let target = if kind_matches { target } else { None };
    match target {
        Some(setter) => {
            let value = get_value();
            setter(value);
            true
        }
        None => false,
    }
}

/// フェードノードの状態。
#[derive(Clone, Debug, Default)]
pub struct FadeNodeState {
    /// 名前（無ければ None）。
    pub name: Option<String>,
    /// フェードがキュー済みか。
    pub fade_queued_current: bool,
    /// 前回フェード値。
    pub last_fade: f32,
    /// 現在フェード値。
    pub current_fade: f32,
}

impl FadeNodeState {
    /// フェード処理: タスクプロセッサが存在すればキューへ登録（優先度 1）し、
    /// キュー済みフラグを立て、カリングシームを呼び、フェード値を対象値へ揃える。
    /// 戻り値: 登録した名前（名前が無ければ空文字）。
    pub fn queue_fade(
        &mut self,
        has_task_processor: bool,
        target_fade: f32,
        enqueue: &mut dyn FnMut(&str, u32),
        cull: &mut dyn FnMut(),
    ) -> Option<String> {
        if has_task_processor {
            let name = self.name.clone().unwrap_or_default();
            enqueue(&name, 1);
            self.fade_queued_current = true;
            cull();
            self.last_fade = target_fade;
            self.current_fade = target_fade;
            Some(name)
        } else {
            None
        }
    }
}

/// グローバルな要素カーソル。
#[derive(Clone, Debug)]
pub struct GlobalElementCursor {
    /// 現在位置。
    pub index: usize,
    /// 要素列。
    pub elements: Vec<i32>,
}

impl GlobalElementCursor {
    /// 次の要素を返し、位置を 1 進める。
    pub fn next(&mut self) -> i32 {
        let i = self.index;
        let e = self.elements[i];
        self.index = i + 1;
        e
    }
}

/// 2フィールドの書き出し処理。
///
/// 順序: 前処理シーム → 通知シーム → フィールド1（4バイト）を書き出し戻り値を累積 →
/// フィールド2（4バイト）を書き出し累積 → メンバ呼び出しシーム2つ。
/// 戻り値: 累積した書き出し量。
pub fn write_two_fields(
    field_a: u32,
    field_b: u32,
    notify_value: u32,
    pre: &mut dyn FnMut(),
    notify: &mut dyn FnMut(u32),
    write: &mut dyn FnMut(u32) -> u32,
    call_a: &mut dyn FnMut(),
    call_b: &mut dyn FnMut(),
) -> u32 {
    pre();
    notify(notify_value);
    let mut total = 0u32;
    total += write(field_a);
    total += write(field_b);
    call_a();
    call_b();
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_object_factory() {
        let o = create_small_particle_object(true).unwrap();
        assert_eq!(o, SmallParticleObject::default());
        assert!(create_small_particle_object(false).is_none());
    }

    #[test]
    fn holder_ctor_zeroes_field() {
        assert_eq!(InterpFieldHolder::new().field_7c, 0);
    }

    #[test]
    fn bool_interp_assignment() {
        let mut got = None;
        let mut setter = |v: bool| got = Some(v);
        let mut get = || true;
        assert!(assign_bool_interp(Some(&mut setter), &mut get));
        assert_eq!(got, Some(true));
        let mut get2 = || false;
        assert!(!assign_bool_interp(None, &mut get2));
    }

    #[test]
    fn fade_queue_only_with_processor() {
        let mut s = FadeNodeState::default();
        let mut enqueued = Vec::new();
        let mut enqueue = |n: &str, p: u32| enqueued.push((n.to_string(), p));
        let mut cull = || {};
        assert!(s.queue_fade(false, 0.5, &mut enqueue, &mut cull).is_none());
        let name = s.queue_fade(true, 0.5, &mut enqueue, &mut cull).unwrap();
        assert_eq!(name, "");
        assert_eq!(enqueued, vec![("".to_string(), 1)]);
        assert!(s.fade_queued_current);
        assert_eq!(s.last_fade, 0.5);
        assert_eq!(s.current_fade, 0.5);
    }

    #[test]
    fn cursor_advances() {
        let mut c = GlobalElementCursor { index: 0, elements: vec![10, 20] };
        assert_eq!(c.next(), 10);
        assert_eq!(c.next(), 20);
        assert_eq!(c.index, 2);
    }
}
