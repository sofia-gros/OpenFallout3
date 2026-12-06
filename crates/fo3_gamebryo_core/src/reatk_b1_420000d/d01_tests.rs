// Tests for d01, written from the trace before the implementation.
// 0x0042d160: archive branch when the archive global exists and lookup(path, 0) != 0.
//   index == 12: twelve chained loads; first load gets prev = 0, later loads get
//   the running result when it is non-null, and their results are discarded.
//   index != 0 && arg2: load slot 0, then load slot index with that result.
//   otherwise: single load of slot index with prev = 0.
//   The archive branch never registers.
// Non-archive branch: build "Data\Meshes\" + path, cut at the last backslash,
// append "\*.KF", scan. With locomotion and a non-empty path containing a
// backslash: locomotion scan (into the same list when one exists), then the
// Hurt\IdleAnims scan whose list is registered with flag true, drained into the
// sink and deleted. Finally register(path, list, false) and return the list.
// No backslash in the built path: return 0 with no scan and no register.
// 0x00430090: with flag false and the settings bit set, only the deferred flag
// is set to 1. Otherwise model entries whose two counters sum to zero are
// removed, destroyed and freed in order; animation entries additionally need
// the loader size outside [0x5c, 0x61) (or no loader). Deferred flag ends at 0.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn kf_seams(log: &Log) -> KfSeams {
    let l = log.clone();
    KfSeams {
        lookup: Box::new(move |path, slot| {
            l.borrow_mut().push(format!("lookup:{path}:{slot}"));
            if slot == 0 {
                77
            } else {
                100 + slot as u32
            }
        }),
        load_one: Box::new(move |src, _prev| 1000 + src),
        scan: Box::new(move |_dir, _base, _flag, _into| 0),
        register: Box::new(move |_name, _list, _flag| {}),
        list_items: Box::new(move |_list| Vec::new()),
        sink_item: Box::new(move |_item| {}),
        delete_list: Box::new(move |_list| {}),
    }
}

#[test]
fn kf_archive_index12_chains_twelve_loads() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let loads: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = kf_seams(&log);
    let ld = loads.clone();
    seams.load_one = Box::new(move |src, prev| {
        ld.borrow_mut().push(format!("{src}/{prev}"));
        if src == 100 {
            0
        } else {
            2000 + src
        }
    });
    let mut events = Vec::new();
    let r = load_kf_files(true, "a\\b.kf", false, false, 12, &mut seams, &mut events);
    let loads = loads.borrow();
    assert_eq!(loads.len(), 12);
    // slot 0 first: lookup(path,0)=77 -> load(77,0)
    assert_eq!(loads[0], "77/0");
    // slot 1: src=101; the running result after slot 0 is 2077, passed as prev,
    // and the load result (2101) is discarded, so slot 2 still sees 2077.
    assert_eq!(loads[1], "101/2077");
    assert_eq!(loads[2], "102/2077");
    assert_eq!(r, 2077);
}

#[test]
fn kf_archive_index_and_arg2_loads_slot0_then_index() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = kf_seams(&log);
    let mut events = Vec::new();
    let r = load_kf_files(true, "p", false, true, 5, &mut seams, &mut events);
    // load(lookup(p,0)=77, 0) = 1077 returned; second load result discarded.
    assert_eq!(r, 1077);
    let log = log.borrow();
    assert_eq!(
        *log,
        vec!["lookup:p:0".to_string(), "lookup:p:0".to_string(), "lookup:p:5".to_string()]
    );
}

#[test]
fn kf_archive_single_load_when_arg2_clear() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = kf_seams(&log);
    let mut events = Vec::new();
    let r = load_kf_files(true, "p", false, false, 3, &mut seams, &mut events);
    assert_eq!(r, 1103);
}

#[test]
fn kf_no_backslash_returns_zero_without_scan() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let scans: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = kf_seams(&log);
    // archive lookup returns 0 for slot 0 -> non-archive branch
    seams.lookup = Box::new(move |_path, _slot| 0);
    let sc = scans.clone();
    seams.scan = Box::new(move |dir, base, flag, into| {
        sc.borrow_mut().push(format!("{dir}|{base}|{flag}|{into}"));
        42
    });
    let mut events = Vec::new();
    // "Data\Meshes\" + "plain" still contains backslashes from the prefix, so
    // the cut point is the prefix's last backslash.
    let r = load_kf_files(true, "plain", false, false, 0, &mut seams, &mut events);
    assert_eq!(r, 42);
    assert_eq!(*scans.borrow(), vec!["Data\\Meshes\\*.KF|plain|true|0".to_string()]);
}

#[test]
fn kf_locomotion_scans_and_hurt_registration() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let scans: Log = Rc::new(RefCell::new(Vec::new()));
    let regs: Log = Rc::new(RefCell::new(Vec::new()));
    let sunk: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = kf_seams(&log);
    seams.lookup = Box::new(move |_path, _slot| 0);
    let sc = scans.clone();
    let mut n = 0;
    seams.scan = Box::new(move |dir, base, flag, into| {
        sc.borrow_mut().push(format!("{dir}|{base}|{flag}|{into}"));
        n += 1;
        match n {
            1 => 10,
            2 => 20,
            _ => 30,
        }
    });
    let rg = regs.clone();
    seams.register = Box::new(move |name, list, flag| {
        rg.borrow_mut().push(format!("{name}|{list}|{flag}"));
    });
    seams.list_items = Box::new(move |list| if list == 30 { vec![5, 6] } else { Vec::new() });
    let sk = sunk.clone();
    seams.sink_item = Box::new(move |item| sk.borrow_mut().push(format!("{item}")));
    let mut events = Vec::new();
    let r = load_kf_files(false, "char\\idle.kf", true, false, 0, &mut seams, &mut events);
    assert_eq!(r, 10);
    assert_eq!(
        *scans.borrow(),
        vec![
            "Data\\Meshes\\char\\*.KF|char\\idle.kf|true|0".to_string(),
            "Data\\Meshes\\char\\Locomotion\\*.KF|char\\Locomotion\\|true|10".to_string(),
            "Data\\Meshes\\char\\Locomotion\\Hurt\\*.KF|char\\Locomotion\\Hurt\\IdleAnims|true|0".to_string(),
        ]
    );
    assert_eq!(
        *regs.borrow(),
        vec![
            "char\\Locomotion\\Hurt\\IdleAnims|30|true".to_string(),
            "char\\idle.kf|10|false".to_string(),
        ]
    );
    assert_eq!(*sunk.borrow(), vec!["5".to_string(), "6".to_string()]);
}

fn purge_entry(key: &str, a: i32, b: i32, loader: u32) -> PurgeEntry {
    PurgeEntry {
        key: key.to_string(),
        sum_a: a,
        sum_b: b,
        loader,
    }
}

#[test]
fn purge_deferred_when_flag_clear_and_settings_bit_set() {
    let mut st = PurgeState {
        deferred: 0,
        models: vec![purge_entry("m", 0, 0, 0)],
        anims: Vec::new(),
        events: Vec::new(),
    };
    purge_unused_models(&mut st, false, Some(true), &mut |_| 0);
    assert_eq!(st.deferred, 1);
    assert_eq!(st.models.len(), 1);
}

#[test]
fn purge_removes_zero_sum_models_in_order() {
    let mut st = PurgeState {
        deferred: 1,
        models: vec![
            purge_entry("a", 1, -1, 0),
            purge_entry("b", 2, 0, 0),
            purge_entry("c", 0, 0, 0),
        ],
        anims: Vec::new(),
        events: Vec::new(),
    };
    purge_unused_models(&mut st, true, None, &mut |_| 0);
    assert_eq!(st.models.len(), 1);
    assert_eq!(st.models[0].key, "b");
    assert_eq!(
        st.events,
        vec![
            "remove:a".to_string(),
            "destroy:a".to_string(),
            "free:a".to_string(),
            "remove:c".to_string(),
            "destroy:c".to_string(),
            "free:c".to_string(),
        ]
    );
    assert_eq!(st.deferred, 0);
}

#[test]
fn purge_anim_loader_size_window() {
    let mut st = PurgeState {
        deferred: 0,
        models: Vec::new(),
        anims: vec![
            purge_entry("noload", 0, 0, 0),
            purge_entry("small", 0, 0, 7),
            purge_entry("mid", 0, 0, 8),
            purge_entry("big", 0, 0, 9),
            purge_entry("busy", 1, 0, 0),
        ],
        events: Vec::new(),
    };
    purge_unused_models(&mut st, true, None, &mut |loader| match loader {
        7 => 0x10,
        8 => 0x5e,
        _ => 0x61,
    });
    let keys: Vec<&str> = st.anims.iter().map(|e| e.key.as_str()).collect();
    assert_eq!(keys, vec!["mid", "busy"]);
}
