use crate::reatk_b1_5a0000a::mod_d_005ac0c0::*;

#[test]
fn ac0c0_tnam_returns_and_drops_uncompiled() {
    let chunks = vec![Chunk::Inam(7), Chunk::Tnam(9)];
    let mut ev = Vec::new();
    let st = load_script_chunks(&chunks, &mut ev);
    assert_eq!(st.form_id, 7);
    assert_eq!(st.target, 9);
    assert!(!st.data_present);
}

#[test]
fn ac0c0_compiled_kept_and_refs() {
    let chunks = vec![
        Chunk::Scda(vec![1, 2, 3]),
        Chunk::Scro(11),
        Chunk::Scrv(12),
        Chunk::Schr { convert_endian: true },
        Chunk::Tnam(1),
        Chunk::Inam(99), // after return: never processed
    ];
    let mut ev = Vec::new();
    let st = load_script_chunks(&chunks, &mut ev);
    assert!(st.data_present);
    assert_eq!(st.refs, vec![(11, 0), (0, 12)]);
    assert_eq!(st.form_id, 0);
    assert!(ev.contains(&"endian_swap".to_string()));
}

#[test]
fn ac0c0_var_name_flow() {
    let chunks = vec![
        Chunk::SlsdScvr { nested_is_slsd: true, new_var: Some("v".into()), name: None },
        Chunk::SlsdScvr { nested_is_slsd: false, new_var: None, name: Some("named".into()) },
    ];
    let mut ev = Vec::new();
    let st = load_script_chunks(&chunks, &mut ev);
    assert_eq!(st.vars, vec!["named".to_string()]);
}
