// Tests for d14 (0x00438510), written from the trace before implementation.
// Order: guard tag 10, zero the object, set the global byte, the init call,
// then the global copies in source order (the squared value is computed
// from its source; the five equal fields take the shared source; a barrier
// sits between the b28 and b24 copies). The first allocation is set up,
// guard tag 0x12 opens: init call, two allocations, the guard closes, and
// the third allocation happens only when the small count exceeds 1. The
// manager global is allocated and initialised with p1 cast to int; two more
// calls follow. The exterior capacity is raised to (grids + 2) * grids + 1
// when smaller; the interior count is raised to at least 1; both slot
// arrays are allocated at those sizes and zeroed. The sentinel fields take
// 0x7fffffff, the parent is stored and receives the derived object when
// present, p3/p5 are stored, the q object contributes its nested values
// (0 when any link is missing), the grid square raises its floor, the
// function pointer global is set, and the final object is constructed.
use super::*;

fn sources() -> CtorSources {
    CtorSources {
        squared_source: 3.0,
        one_source: 1.5,
        count_small: 1,
        interior_count: 0,
        exterior_cap: 10,
        grids: 5,
        caf0: 0,
        values: Vec::new(),
        float_source: 0.25,
        byte_source: 3,
    }
}

fn seams() -> CtorSeams {
    let mut n = 1000;
    CtorSeams {
        vtable_id: 4242,
        fn_ptr_value: 777,
        alloc: Box::new(move |_tag| {
            n += 1;
            n
        }),
    }
}

fn params() -> CtorParams {
    CtorParams {
        p1: 12,
        p2: 0,
        p3: 34,
        p4: None,
        p5: 56,
    }
}

#[test]
fn sizes_and_sentinels() {
    let mut g = CtorGlobals::default();
    let mut ev = Vec::new();
    let m = tes_manager_new(&params(), &sources(), &mut g, &mut seams(), &mut ev);
    assert_eq!(g.exterior_cap, 36);
    assert_eq!(g.interior_count, 1);
    assert_eq!(m.slot38.len(), 1);
    assert_eq!(m.slot3c.len(), 36);
    assert!(m.slot38.iter().all(|s| s.is_none()));
    assert!(m.slot3c.iter().all(|s| s.is_none()));
    assert_eq!(g.caf0, 25);
    assert_eq!(g.squared, 9.0);
    assert_eq!(m.f24, i32::MAX);
    assert_eq!(m.f2c, i32::MAX);
    assert_eq!(m.f4c, i32::MAX);
    assert_eq!(m.fb4, 1);
    assert_eq!(m.fb5, 1);
    assert_eq!(m.f10, 34);
    assert_eq!(m.f14, 56);
    assert_eq!(m.vtable, 4242);
    assert_eq!(g.fn_ptr, 777);
}

#[test]
fn small_count_gates_third_alloc() {
    let mut g = CtorGlobals::default();
    let mut ev = Vec::new();
    let _m = tes_manager_new(&params(), &sources(), &mut g, &mut seams(), &mut ev);
    assert!(!ev.iter().any(|e| e == "alloc:00aa9df0"));
    let mut src = sources();
    src.count_small = 2;
    let mut g = CtorGlobals::default();
    let mut ev = Vec::new();
    let _m = tes_manager_new(&params(), &src, &mut g, &mut seams(), &mut ev);
    assert!(ev.iter().any(|e| e == "alloc:00aa9df0"));
    // The guard closes before that allocation.
    let ge = ev.iter().position(|e| e == "guard_end:18").unwrap();
    let al = ev.iter().position(|e| e == "alloc:00aa9df0").unwrap();
    assert!(ge < al);
}

#[test]
fn parent_and_qobject_values() {
    let mut p = params();
    p.p2 = 88;
    p.p4 = Some(QObj {
        sub28: Some(77),
        val20: Some(99),
    });
    let mut g = CtorGlobals::default();
    let mut ev = Vec::new();
    let m = tes_manager_new(&p, &sources(), &mut g, &mut seams(), &mut ev);
    assert_eq!(m.parent, 88);
    assert!(ev.iter().any(|e| e == "parent_v55"));
    assert_eq!(m.f1c, 77);
    assert_eq!(m.f20, 99);
    let mut p = params();
    p.p4 = Some(QObj {
        sub28: None,
        val20: None,
    });
    let mut g = CtorGlobals::default();
    let mut ev = Vec::new();
    let m = tes_manager_new(&p, &sources(), &mut g, &mut seams(), &mut ev);
    assert_eq!(m.f1c, 0);
    assert_eq!(m.f20, 0);
}
