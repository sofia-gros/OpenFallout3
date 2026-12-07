use std::cell::RefCell;
use std::rc::Rc;
use fo3_script::vv134_520000::part01::*;

fn form(flags: u8) -> QuestForm {
    QuestForm { flags, id: 0x1234, editor_id: "TestQuest".to_string() }
}

fn objective(state: i32) -> QuestObjective {
    QuestObjective { state, set_state_log: Vec::new() }
}

type Reports = Rc<RefCell<Vec<ScriptErrorReport>>>;

fn reports() -> (Reports, impl FnMut(ScriptErrorReport)) {
    let store: Reports = Rc::new(RefCell::new(Vec::new()));
    let sink = store.clone();
    (store, move |r: ScriptErrorReport| sink.borrow_mut().push(r))
}

// ---- 0x0052db10 set_objective_completed ----

#[test]
fn completed_extract_failure_returns_false() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(0)];
    let mut extract = |_f: &mut Option<usize>, _s: &mut i32, _e: &mut i32| false;
    let mut find = |_q: usize, _s: i32| -> Option<usize> { panic!("must not look up") };
    let (_store, mut report) = reports();
    assert!(!set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert!(entries[0].set_state_log.is_empty());
}

#[test]
fn completed_enabled_converts_low_states() {
    for (state, expected) in [(0, 2), (1, 3), (-1, 3)] {
        let forms = vec![form(0)];
        let mut entries = vec![objective(state)];
        let mut extract = |f: &mut Option<usize>, s: &mut i32, e: &mut i32| {
            *f = Some(0);
            *s = 7;
            *e = 1;
            true
        };
        let mut find = |_q: usize, s: i32| {
            assert_eq!(s, 7);
            Some(0usize)
        };
        let (_store, mut report) = reports();
        assert!(set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
        assert_eq!(entries[0].set_state_log, vec![expected], "state {state}");
    }
}

#[test]
fn completed_enabled_state_above_one_writes_nothing() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(2)];
    let mut extract = |f: &mut Option<usize>, _s: &mut i32, e: &mut i32| {
        *f = Some(0);
        *e = 1;
        true
    };
    let mut find = |_q: usize, _s: i32| Some(0usize);
    let (_store, mut report) = reports();
    assert!(set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert!(entries[0].set_state_log.is_empty());
}

#[test]
fn completed_disabled_sets_zero_regardless_of_state() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(5)];
    let mut extract = |f: &mut Option<usize>, _s: &mut i32, e: &mut i32| {
        *f = Some(0);
        *e = 0;
        true
    };
    let mut find = |_q: usize, _s: i32| Some(0usize);
    let (_store, mut report) = reports();
    assert!(set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert_eq!(entries[0].set_state_log, vec![0]);
}

#[test]
fn completed_flag_gate_blocks_state_write() {
    let forms = vec![form(2)];
    let mut entries = vec![objective(0)];
    let mut extract = |f: &mut Option<usize>, _s: &mut i32, e: &mut i32| {
        *f = Some(0);
        *e = 1;
        true
    };
    let mut find = |_q: usize, _s: i32| Some(0usize);
    let (_store, mut report) = reports();
    assert!(set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert!(entries[0].set_state_log.is_empty());
}

#[test]
fn completed_missing_entry_reports_objective_error() {
    let forms = vec![form(0)];
    let mut entries: Vec<QuestObjective> = Vec::new();
    let mut extract = |f: &mut Option<usize>, s: &mut i32, _e: &mut i32| {
        *f = Some(0);
        *s = 9;
        true
    };
    let mut find = |_q: usize, _s: i32| None;
    let (store, mut report) = reports();
    assert!(set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    let got = store.borrow();
    assert_eq!(got.len(), 1);
    match &got[0] {
        ScriptErrorReport::ObjectiveMissing { index, quest_name, quest_id } => {
            assert_eq!(*index, 9);
            assert_eq!(quest_name, "TestQuest");
            assert_eq!(*quest_id, 0x1234);
        }
        _ => panic!("wrong report kind"),
    }
    assert_eq!(got[0].format(), OBJECTIVE_MISSING_FORMAT);
}

#[test]
fn completed_null_form_reports_placeholder_quest_error() {
    let forms = vec![form(0)];
    let mut entries: Vec<QuestObjective> = Vec::new();
    let mut extract = |f: &mut Option<usize>, _s: &mut i32, _e: &mut i32| {
        *f = None;
        true
    };
    let mut find = |_q: usize, _s: i32| -> Option<usize> { panic!("must not look up") };
    let (store, mut report) = reports();
    assert!(set_objective_completed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    let got = store.borrow();
    assert_eq!(got.len(), 1);
    match &got[0] {
        ScriptErrorReport::QuestMissing { quest_name, quest_id } => {
            assert_eq!(quest_name, "");
            assert_eq!(*quest_id, 0);
        }
        _ => panic!("wrong report kind"),
    }
    assert_eq!(got[0].format(), QUEST_MISSING_FORMAT);
}

// ---- 0x0052dc00 set_objective_displayed ----

#[test]
fn displayed_extract_failure_returns_false() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(0)];
    let mut extract = |_q: &mut Option<usize>, _i: &mut u32, _s: &mut u32| false;
    let mut find = |_q: usize, _i: u32| -> Option<usize> { panic!("must not look up") };
    let (_store, mut report) = reports();
    assert!(!set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert!(entries[0].set_state_log.is_empty());
}

#[test]
fn displayed_state_nonzero_sets_one_when_bit_clear() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(2)];
    let mut extract = |q: &mut Option<usize>, i: &mut u32, s: &mut u32| {
        *q = Some(0);
        *i = 4;
        *s = 3;
        true
    };
    let mut find = |_q: usize, i: u32| {
        assert_eq!(i, 4);
        Some(0usize)
    };
    let (_store, mut report) = reports();
    assert!(set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert_eq!(entries[0].set_state_log, vec![1]);
}

#[test]
fn displayed_state_nonzero_bit_set_writes_nothing() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(3)];
    let mut extract = |q: &mut Option<usize>, _i: &mut u32, s: &mut u32| {
        *q = Some(0);
        *s = 1;
        true
    };
    let mut find = |_q: usize, _i: u32| Some(0usize);
    let (_store, mut report) = reports();
    assert!(set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert!(entries[0].set_state_log.is_empty());
}

#[test]
fn displayed_state_zero_sets_zero() {
    let forms = vec![form(0)];
    let mut entries = vec![objective(1)];
    let mut extract = |q: &mut Option<usize>, _i: &mut u32, s: &mut u32| {
        *q = Some(0);
        *s = 0;
        true
    };
    let mut find = |_q: usize, _i: u32| Some(0usize);
    let (_store, mut report) = reports();
    assert!(set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert_eq!(entries[0].set_state_log, vec![0]);
}

#[test]
fn displayed_flag_gate_blocks_state_write() {
    let forms = vec![form(2)];
    let mut entries = vec![objective(0)];
    let mut extract = |q: &mut Option<usize>, _i: &mut u32, s: &mut u32| {
        *q = Some(0);
        *s = 1;
        true
    };
    let mut find = |_q: usize, _i: u32| Some(0usize);
    let (_store, mut report) = reports();
    assert!(set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    assert!(entries[0].set_state_log.is_empty());
}

#[test]
fn displayed_missing_objective_reports_objective_error() {
    let forms = vec![form(0)];
    let mut entries: Vec<QuestObjective> = Vec::new();
    let mut extract = |q: &mut Option<usize>, i: &mut u32, _s: &mut u32| {
        *q = Some(0);
        *i = 11;
        true
    };
    let mut find = |_q: usize, _i: u32| None;
    let (store, mut report) = reports();
    assert!(set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    let got = store.borrow();
    assert_eq!(got.len(), 1);
    match &got[0] {
        ScriptErrorReport::ObjectiveMissing { index, quest_name, quest_id } => {
            assert_eq!(*index, 11);
            assert_eq!(quest_name, "TestQuest");
            assert_eq!(*quest_id, 0x1234);
        }
        _ => panic!("wrong report kind"),
    }
}

#[test]
fn displayed_null_quest_reports_placeholder_quest_error() {
    let forms = vec![form(0)];
    let mut entries: Vec<QuestObjective> = Vec::new();
    let mut extract = |q: &mut Option<usize>, _i: &mut u32, _s: &mut u32| {
        *q = None;
        true
    };
    let mut find = |_q: usize, _i: u32| -> Option<usize> { panic!("must not look up") };
    let (store, mut report) = reports();
    assert!(set_objective_displayed(&mut extract, &forms, &mut entries, &mut find, &mut report));
    let got = store.borrow();
    assert_eq!(got.len(), 1);
    match &got[0] {
        ScriptErrorReport::QuestMissing { quest_name, quest_id } => {
            assert_eq!(quest_name, "");
            assert_eq!(*quest_id, 0);
        }
        _ => panic!("wrong report kind"),
    }
    assert_eq!(got[0].format(), QUEST_MISSING_FORMAT);
}
