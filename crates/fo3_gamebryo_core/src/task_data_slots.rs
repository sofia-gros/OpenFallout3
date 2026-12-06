//! パイロット: タスクデータ族のスロット関数のうち、本体トレースが
//! 要素単位で確定している 5 行をモデルに沿って実装する。
//!
//! 各関数の期待動作は、実装前に台帳トレースだけから固定した
//! (テストはトレースの条件評価順序・呼び出し順序そのままを検証する)。
//! 相手側の未移植呼び出しは named seam として分離し、対象スロットは
//! レイアウト表に記録済みのものだけを使う。

/// パッケージ更新タスクの終了処理 (スロット 6)。
/// 順序: 共有状態の同期呼び出し → クリティカルセクション退出。
pub fn package_update_finish(
    shared_value: u32,
    sync_shared: &mut dyn FnMut(u32),
    leave_critical_section: &mut dyn FnMut(),
) {
    sync_shared(shared_value);
    leave_critical_section();
}

/// スクリプトタスクの対象 (named seam: 有効判定と本体呼び出し)。
pub trait ScriptTarget {
    /// 有効かどうか。本体呼び出しの前に評価される。
    fn enabled(&self) -> bool;
    /// 対象本体の実行。
    fn activate(&mut self);
}

/// アクタースクリプトタスクの訪問処理 (スロット 5)。
/// 対象があり、有効で、大域条件も真のときだけ本体を呼び、カウンタを進める。
/// 評価順序: 対象の有無 → 有効判定 → 大域条件 (短絡順序を保存)。
pub fn actors_script_visit(
    count: &mut u32,
    target: Option<&mut dyn ScriptTarget>,
    global_ready: &mut dyn FnMut() -> bool,
) {
    if let Some(t) = target {
        if t.enabled() && global_ready() {
            t.activate();
            *count += 1;
        }
    }
}

/// 更新対象の受け手 (named seam: 自身の vtable 経由の判定と値設定)。
pub trait UpdateReceiver {
    /// 受け入れ可能かどうか。
    fn is_eligible(&self) -> bool;
    /// 現在アクティブかどうか。
    fn active(&self) -> bool;
    /// 値を設定する (自身の vtable 経由)。
    fn set_value(&mut self, value: f32);
}

/// アクター更新タスクの訪問処理 (スロット 5)。
/// 受け手があり受け入れ可能なとき: アクティブなら 0.0 を設定し、
/// その後にカウンタを進める (設定の有無にかかわらず進める)。
pub fn actor_update_visit(count: &mut u32, receiver: Option<&mut dyn UpdateReceiver>) {
    if let Some(r) = receiver {
        if r.is_eligible() {
            if r.active() {
                r.set_value(0.0);
            }
            *count += 1;
        }
    }
}

/// 仮想ディスパッチ相手 (named seam: バイトオフセット経由の呼び出し)。
pub trait OffsetDispatch {
    /// バイトオフセット位置のスロットを呼び、真偽を返す。
    fn virtual_bool(&self, byte_offset: u32) -> bool;
    /// バイトオフセット位置のスロットを浮動小数引数で呼ぶ。
    fn virtual_f32(&mut self, byte_offset: u32, value: f32);
}

/// アクターのフラグ読み取り (パイロット用の最小表現)。
pub struct ActorFlags {
    /// オフセット 0xb4 のフラグ。
    pub flag_b4: bool,
    /// オフセット 0x79 のフラグ。
    pub flag_79: bool,
}

/// アニメーションタスクの適用処理 (スロット 5、独立呼び出し規約)。
/// アクターがあるとき: オフセット 0x100 の仮想判定が真なら
/// フラグ b4 のときだけ 0x268 を呼ぶ。判定が偽なら
/// フラグ 79 のときだけ 0x268 を呼ぶ。
pub fn animation_task_apply(actor: Option<(&mut dyn OffsetDispatch, &ActorFlags)>) {
    if let Some((a, flags)) = actor {
        if a.virtual_bool(0x100) {
            if flags.flag_b4 {
                a.virtual_f32(0x268, 0.0);
            }
        } else if flags.flag_79 {
            a.virtual_f32(0x268, 0.0);
        }
    }
}

/// 移動タスクの対象アクター (named seam 群)。
pub trait MovementActor {
    /// アクター種別かどうか (最初に評価される)。
    fn is_actor(&self) -> bool;
    /// 有効かどうか。
    fn enabled(&self) -> bool;
    /// 種別 B かどうか (アクターでない場合にのみ評価される)。
    fn is_b(&self) -> bool;
    /// 種別 A かどうか (B でない場合にのみ評価される)。
    fn is_a(&self) -> bool;
    /// バイトオフセット 0x348 のスロット経由の更新呼び出し。
    fn virtual_update(&mut self, byte_offset: u32, value: f32, tick: u32);
    /// 種別 B の直接更新。
    fn update_b(&mut self, value: f32);
    /// 種別 A の直接更新。
    fn update_a(&mut self, value: f32);
}

/// 移動タスクの訪問処理 (スロット 5)。
/// アクターで有効なら、大域の現在値を読んでからオフセット 0x348 経由で
/// 更新する。アクターでなければ B、A の順に種別を見て直接更新する。
/// カウンタは対象の有無にかかわらず最後に必ず進める。
pub fn movement_visit(
    count: &mut u32,
    actor: Option<&mut dyn MovementActor>,
    current_tick: &mut dyn FnMut() -> u32,
) {
    if let Some(a) = actor {
        if a.is_actor() {
            if a.enabled() {
                let tick = current_tick();
                a.virtual_update(0x348, 0.0, tick);
            }
        } else if a.is_b() {
            a.update_b(0.0);
        } else if a.is_a() {
            a.update_a(0.0);
        }
    }
    *count += 1;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    type Log = Rc<RefCell<Vec<String>>>;

    fn new_log() -> Log {
        Rc::new(RefCell::new(Vec::new()))
    }

    #[test]
    fn package_finish_calls_sync_then_leave() {
        let log = new_log();
        let l1 = log.clone();
        let l2 = log.clone();
        package_update_finish(
            42,
            &mut move |v| l1.borrow_mut().push(format!("sync:{v}")),
            &mut move || l2.borrow_mut().push("leave".to_string()),
        );
        assert_eq!(*log.borrow(), vec!["sync:42".to_string(), "leave".to_string()]);
    }

    struct Target {
        log: Log,
        on: bool,
    }
    impl ScriptTarget for Target {
        fn enabled(&self) -> bool {
            self.log.borrow_mut().push("enabled".to_string());
            self.on
        }
        fn activate(&mut self) {
            self.log.borrow_mut().push("activate".to_string());
        }
    }

    #[test]
    fn script_visit_all_conditions_true() {
        let log = new_log();
        let mut t = Target { log: log.clone(), on: true };
        let mut count = 0;
        actors_script_visit(&mut count, Some(&mut t), &mut || true);
        assert_eq!(count, 1);
        assert_eq!(*log.borrow(), vec!["enabled".to_string(), "activate".to_string()]);
    }

    #[test]
    fn script_visit_disabled_short_circuits_global() {
        let log = new_log();
        let mut t = Target { log: log.clone(), on: false };
        let mut count = 0;
        let mut global_called = false;
        actors_script_visit(&mut count, Some(&mut t), &mut || {
            global_called = true;
            true
        });
        assert_eq!(count, 0);
        assert!(!global_called);
        assert_eq!(*log.borrow(), vec!["enabled".to_string()]);
    }

    #[test]
    fn script_visit_global_false_and_absent_target() {
        let mut count = 0;
        let log = new_log();
        let mut t = Target { log, on: true };
        actors_script_visit(&mut count, Some(&mut t), &mut || false);
        assert_eq!(count, 0);
        actors_script_visit(&mut count, None, &mut || panic!("must not be called"));
        assert_eq!(count, 0);
    }

    struct Receiver {
        log: Log,
        eligible: bool,
        is_active: bool,
    }
    impl UpdateReceiver for Receiver {
        fn is_eligible(&self) -> bool {
            self.eligible
        }
        fn active(&self) -> bool {
            self.is_active
        }
        fn set_value(&mut self, v: f32) {
            self.log.borrow_mut().push(format!("set:{v}"));
        }
    }

    #[test]
    fn actor_update_eligible_active_sets_then_counts() {
        let log = new_log();
        let mut r = Receiver { log: log.clone(), eligible: true, is_active: true };
        let mut count = 0;
        actor_update_visit(&mut count, Some(&mut r));
        assert_eq!(count, 1);
        assert_eq!(*log.borrow(), vec!["set:0".to_string()]);
    }

    #[test]
    fn actor_update_eligible_inactive_counts_without_set() {
        let log = new_log();
        let mut r = Receiver { log: log.clone(), eligible: true, is_active: false };
        let mut count = 0;
        actor_update_visit(&mut count, Some(&mut r));
        assert_eq!(count, 1);
        assert!(log.borrow().is_empty());
    }

    #[test]
    fn actor_update_ineligible_does_nothing() {
        let log = new_log();
        let mut r = Receiver { log, eligible: false, is_active: true };
        let mut count = 0;
        actor_update_visit(&mut count, Some(&mut r));
        assert_eq!(count, 0);
    }

    struct Dispatch {
        log: Log,
        probe: bool,
    }
    impl OffsetDispatch for Dispatch {
        fn virtual_bool(&self, off: u32) -> bool {
            self.log.borrow_mut().push(format!("bool:{off:x}"));
            self.probe
        }
        fn virtual_f32(&mut self, off: u32, v: f32) {
            self.log.borrow_mut().push(format!("f32:{off:x}:{v}"));
        }
    }

    #[test]
    fn animation_probe_true_with_flag_b4_calls() {
        let log = new_log();
        let mut d = Dispatch { log: log.clone(), probe: true };
        let flags = ActorFlags { flag_b4: true, flag_79: false };
        animation_task_apply(Some((&mut d, &flags)));
        assert_eq!(*log.borrow(), vec!["bool:100".to_string(), "f32:268:0".to_string()]);
    }

    #[test]
    fn animation_probe_true_without_flag_b4_stops() {
        let log = new_log();
        let mut d = Dispatch { log: log.clone(), probe: true };
        let flags = ActorFlags { flag_b4: false, flag_79: true };
        animation_task_apply(Some((&mut d, &flags)));
        assert_eq!(*log.borrow(), vec!["bool:100".to_string()]);
    }

    #[test]
    fn animation_probe_false_uses_flag_79() {
        let log = new_log();
        let mut d = Dispatch { log: log.clone(), probe: false };
        let flags = ActorFlags { flag_b4: false, flag_79: true };
        animation_task_apply(Some((&mut d, &flags)));
        assert_eq!(*log.borrow(), vec!["bool:100".to_string(), "f32:268:0".to_string()]);
        let log2 = new_log();
        let mut d2 = Dispatch { log: log2.clone(), probe: false };
        let flags2 = ActorFlags { flag_b4: true, flag_79: false };
        animation_task_apply(Some((&mut d2, &flags2)));
        assert_eq!(*log2.borrow(), vec!["bool:100".to_string()]);
    }

    struct Mover {
        log: Log,
        actor: bool,
        on: bool,
        b: bool,
        a: bool,
    }
    impl MovementActor for Mover {
        fn is_actor(&self) -> bool {
            self.log.borrow_mut().push("is_actor".to_string());
            self.actor
        }
        fn enabled(&self) -> bool {
            self.log.borrow_mut().push("enabled".to_string());
            self.on
        }
        fn is_b(&self) -> bool {
            self.log.borrow_mut().push("is_b".to_string());
            self.b
        }
        fn is_a(&self) -> bool {
            self.log.borrow_mut().push("is_a".to_string());
            self.a
        }
        fn virtual_update(&mut self, off: u32, v: f32, tick: u32) {
            self.log.borrow_mut().push(format!("virt:{off:x}:{v}:{tick}"));
        }
        fn update_b(&mut self, v: f32) {
            self.log.borrow_mut().push(format!("b:{v}"));
        }
        fn update_a(&mut self, v: f32) {
            self.log.borrow_mut().push(format!("a:{v}"));
        }
    }

    #[test]
    fn movement_enabled_actor_dispatches_by_offset() {
        let log = new_log();
        let mut m = Mover { log: log.clone(), actor: true, on: true, b: true, a: true };
        let mut count = 0;
        movement_visit(&mut count, Some(&mut m), &mut || 7);
        assert_eq!(count, 1);
        assert_eq!(
            *log.borrow(),
            vec!["is_actor".to_string(), "enabled".to_string(), "virt:348:0:7".to_string()]
        );
    }

    #[test]
    fn movement_actor_not_enabled_skips_kind_checks() {
        let log = new_log();
        let mut m = Mover { log: log.clone(), actor: true, on: false, b: true, a: true };
        let mut count = 0;
        movement_visit(&mut count, Some(&mut m), &mut || panic!("tick must not be read"));
        assert_eq!(count, 1);
        assert_eq!(*log.borrow(), vec!["is_actor".to_string(), "enabled".to_string()]);
    }

    #[test]
    fn movement_non_actor_falls_through_b_then_a() {
        let log = new_log();
        let mut m = Mover { log: log.clone(), actor: false, on: false, b: false, a: true };
        let mut count = 0;
        movement_visit(&mut count, Some(&mut m), &mut || 0);
        assert_eq!(count, 1);
        assert_eq!(
            *log.borrow(),
            vec!["is_actor".to_string(), "is_b".to_string(), "is_a".to_string(), "a:0".to_string()]
        );
    }

    #[test]
    fn movement_absent_actor_still_counts() {
        let mut count = 0;
        movement_visit(&mut count, None, &mut || 0);
        assert_eq!(count, 1);
    }
}
