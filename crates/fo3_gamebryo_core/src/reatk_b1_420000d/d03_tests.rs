// Tests for d03, written from the trace before the implementation.
// 0x00425190: the pair is zeroed and the name set first. An empty model is
// initialised and loaded; a failed load clears the name and returns. A first
// entry passing the A test is attached directly, or via a fresh node when its
// name matches the seam constant. Otherwise all A-or-B entries are attached
// in order with running indices; none found returns early. Then the post
// process, the optional controller notify (only with a non-empty node name),
// the two property checks (0xb then 0xa) inside the clamped counter window,
// the warning log (two-argument form when the model name is non-empty), and
// the final call when a is set, with skip = b or the check result.
// 0x00425a10: context guard with the stored id. Key A resolves first, else
// key B. A resolved texture marks loaded and returns; its inner texture is
// prepared only for type 3 with flag2 clear. Without a texture the archive
// file is opened: the TLS block flag is forced to 1 while flag2 is set and
// always restored; the special-name test picks creator A over creator B.
// Without a file, key A logs the masked entry fields, else key B logs itself.
use super::*;
use std::cell::RefCell;
use std::rc::Rc;

type Log = Rc<RefCell<Vec<String>>>;

fn entry(is_a: bool, is_b: bool, name: Option<&str>) -> EntryData {
    EntryData {
        is_a,
        is_b,
        name: name.map(|s| s.to_string()),
    }
}

fn model_seams(_log: &Log) -> ModelSeams {
    ModelSeams {
        load_name_const: "root".to_string(),
        match_name_const: "matched".to_string(),
        model_load: Box::new(move |_m| true),
        new_node: Box::new(move || 900),
        post_process: Box::new(move |_node| {}),
        cast_extra: Box::new(move |_child| None),
        notify: Box::new(move |_c, _name| {}),
        find_prop: Box::new(move |_node, _id| None),
        prop_id_a: 111,
        prop_id_b: 222,
        remove_prop: Box::new(move |_node, _id| {}),
        warn_log: Box::new(move |_args| {}),
        check_node: Box::new(move |_node| false),
        final_call: Box::new(move |_node, _b, _skip| {}),
    }
}

fn loaded(_model: ModelData) -> LoadedState {
    LoadedState {
        pair: [5, 6],
        name: None,
        node: None,
        counter: 0,
        global_flag: false,
        events: Vec::new(),
        node_child: None,
    }
}

#[test]
fn first_entry_a_attached_directly() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = model_seams(&log);
    let mut st = loaded(ModelData {
        count: 1,
        entries: vec![Some(entry(true, false, Some("other")))],
        name: "m.nif".to_string(),
    });
    let mut model = ModelData {
        count: 1,
        entries: vec![Some(entry(true, false, Some("other")))],
        name: "m.nif".to_string(),
    };
    load_model_into_node(&mut st, &mut model, "p.nif", false, false, &mut seams);
    let node = st.node.as_ref().expect("node");
    assert_eq!(node.id, 1); // entry identity 1 (index + 1); no Attach in this arm
    assert!(node.attached.is_empty());
    assert_eq!(st.pair, [0, 0]);
    assert_eq!(st.name.as_deref(), Some("p.nif"));
}

#[test]
fn first_entry_a_matching_name_uses_fresh_node() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let seams = &mut model_seams(&log);
    let mut st = loaded(ModelData {
        count: 0,
        entries: Vec::new(),
        name: String::new(),
    });
    let mut model = ModelData {
        count: 1,
        entries: vec![Some(entry(true, false, Some("matched")))],
        name: String::new(),
    };
    load_model_into_node(&mut st, &mut model, "p", false, false, seams);
    let node = st.node.as_ref().expect("node");
    assert_eq!(node.id, 900);
    assert_eq!(node.attached, vec![(0, 1)]);
}

#[test]
fn fallback_attaches_all_ab_entries() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let seams = &mut model_seams(&log);
    let mut st = loaded(ModelData {
        count: 0,
        entries: Vec::new(),
        name: String::new(),
    });
    let mut model = ModelData {
        count: 4,
        entries: vec![
            Some(entry(false, false, None)),
            Some(entry(false, true, None)),
            None,
            Some(entry(true, false, None)),
        ],
        name: String::new(),
    };
    load_model_into_node(&mut st, &mut model, "p", false, false, seams);
    let node = st.node.as_ref().expect("node");
    assert_eq!(node.id, 900);
    assert_eq!(node.attached, vec![(0, 2), (1, 4)]);
}

#[test]
fn empty_model_failed_load_clears_name() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = model_seams(&log);
    seams.model_load = Box::new(move |_m| false);
    let mut st = loaded(ModelData {
        count: 0,
        entries: Vec::new(),
        name: String::new(),
    });
    let mut model = ModelData {
        count: 0,
        entries: Vec::new(),
        name: String::new(),
    };
    load_model_into_node(&mut st, &mut model, "p", false, false, &mut seams);
    assert_eq!(st.name, None);
    assert!(st.node.is_none());
}

#[test]
fn prop_checks_warn_and_final_call_skip() {
    let log: Log = Rc::new(RefCell::new(Vec::new()));
    let calls: Log = Rc::new(RefCell::new(Vec::new()));
    let mut seams = model_seams(&log);
    seams.find_prop = Box::new(move |_node, id| if id == 0xb { Some(111) } else { None });
    let c = calls.clone();
    seams.remove_prop = Box::new(move |_node, id| c.borrow_mut().push(format!("rm:{id}")));
    let c = calls.clone();
    seams.warn_log = Box::new(move |args| c.borrow_mut().push(format!("warn:{}", args.len())));
    let c = calls.clone();
    seams.final_call = Box::new(move |_node, b, skip| {
        c.borrow_mut().push(format!("fin:{b}:{skip}"))
    });
    let mut st = loaded(ModelData {
        count: 0,
        entries: Vec::new(),
        name: String::new(),
    });
    let mut model = ModelData {
        count: 1,
        entries: vec![Some(entry(true, false, None))],
        name: "m.nif".to_string(),
    };
    load_model_into_node(&mut st, &mut model, "p", true, false, &mut seams);
    assert_eq!(
        *calls.borrow(),
        vec!["rm:11".to_string(), "warn:2".to_string(), "fin:false:false".to_string()]
    );
    assert_eq!(st.counter, 0);
}

fn tex(inner: Option<i32>) -> TexModel {
    TexModel {
        inner: inner.map(|ty| InnerTex { ty }),
    }
}

fn queued() -> QueuedTexture {
    QueuedTexture {
        ctx_id: 3,
        key_a: 0,
        key_b: 0,
        tex: None,
        loaded: 0,
        flag2: false,
        tls_block: 0,
        events: Vec::new(),
    }
}

fn tex_seams() -> TexSeams {
    TexSeams {
        resolve_a: Box::new(move |_k| None),
        resolve_b: Box::new(move |_k| None),
        archive_open: Box::new(move || None),
        is_special_name: Box::new(move |_n| false),
        create_a: Box::new(move |_n| tex(None)),
        create_b: Box::new(move |_n| tex(None)),
        entry_fields: Box::new(move |_k| (0, 0)),
    }
}

#[test]
fn resolved_texture_prepares_only_type3_without_flag2() {
    let mut q = queued();
    q.key_a = 5;
    let mut seams = tex_seams();
    seams.resolve_a = Box::new(move |_k| Some(tex(Some(3))));
    load_queued_texture(&mut q, &mut seams);
    assert_eq!(q.loaded, 1);
    assert_eq!(q.events, vec!["ctx_enter:3".to_string(), "prepare".to_string()]);

    let mut q = queued();
    q.key_a = 5;
    q.flag2 = true;
    let mut seams = tex_seams();
    seams.resolve_a = Box::new(move |_k| Some(tex(Some(3))));
    load_queued_texture(&mut q, &mut seams);
    assert_eq!(q.loaded, 1);
    assert_eq!(q.events, vec!["ctx_enter:3".to_string()]);
}

#[test]
fn archive_branch_creates_and_restores_tls() {
    let mut q = queued();
    q.flag2 = true;
    q.tls_block = 7;
    let mut seams = tex_seams();
    seams.archive_open = Box::new(move || Some("a.dds".to_string()));
    seams.is_special_name = Box::new(move |_n| true);
    seams.create_a = Box::new(move |_n| tex(None));
    load_queued_texture(&mut q, &mut seams);
    assert!(q.tex.is_some());
    assert_eq!(q.tls_block, 7);
    assert_eq!(
        q.events,
        vec![
            "ctx_enter:3".to_string(),
            "tls_during:1".to_string(),
            "create_a:a.dds".to_string()
        ]
    );
}

#[test]
fn missing_file_logs_masked_key_a_fields() {
    let mut q = queued();
    q.key_a = 9;
    let mut seams = tex_seams();
    seams.entry_fields = Box::new(move |_k| (0xffff_ffff, 0xffff_ffff));
    load_queued_texture(&mut q, &mut seams);
    assert_eq!(
        q.events,
        vec![
            "ctx_enter:3".to_string(),
            "error_a:2147483647:1073741823".to_string()
        ]
    );
}
