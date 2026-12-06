use crate::reatk_b1_5a0000a::mod_b_005aef00::*;
use crate::reatk_b1_5a0000a::mod_b_005ae9d0::*;

fn table() -> FunctionTable {
    FunctionTable {
        num_params: vec![2],
        param_type_ids: vec![vec![1, 0x16]],
        param_categories: vec![0, 0xb],
    }
}

#[test]
fn aef00_form_and_magic() {
    let mut data = FunctionData { function: 0, params: vec![Some(0x10), Some(77)] };
    let mut rep = Vec::new();
    init_function_params(true, Some(&mut data), &table(),
        |_, i| i == 0, |v| v, |v| Some(v + 100), |v| Some(v + 200),
        |_, _| Some((5, vec![1, 2])), &mut rep);
    // param0: form 0x10 -> resolve 0x74 -> category of type 1 is 0 -> wait: type_ids[0]=1, categories[1]=0xb -> magic
    assert_eq!(data.params[0], Some(0x10 + 100 + 200));
    assert!(rep.iter().any(|r| r.contains("var_missing")));
}

#[test]
fn aef00_missing_form_reports() {
    let mut data = FunctionData { function: 0, params: vec![Some(0x10), Some(1)] };
    let mut rep = Vec::new();
    init_function_params(true, Some(&mut data), &table(),
        |_, i| i == 0, |v| v, |_| None, |v| Some(v),
        |_, _| None, &mut rep);
    assert_eq!(data.params[0], None);
    assert_eq!(rep.len(), 1);
}

#[test]
fn aef00_null_owner_noop() {
    let mut data = FunctionData { function: 0, params: vec![Some(1), Some(2)] };
    let mut rep = Vec::new();
    init_function_params(false, Some(&mut data), &table(),
        |_, _| true, |v| v, |v| Some(v), |v| Some(v), |_, _| None, &mut rep);
    assert!(rep.is_empty());
}

#[test]
fn ae9d0_full_flow() {
    let owner = OwnerInfo { id: 9, kind: 1, name: "own".into() };
    let mut cond = ConditionItem { flags: 4, value: 0x20, function: 3, reference: Some(0x30) };
    let mut rep = Vec::new();
    let mut ev = Vec::new();
    init_condition_item(&mut cond, Some(&owner), |_| false, |v| v,
        |_| None, |_| None, |o| format!("desc{}", o.id), &mut rep, &mut ev);
    assert_eq!(ev[0], "param_init:3");
    assert!(rep.iter().any(|r| r.starts_with("ref_missing_owner")));
    assert!(rep.iter().any(|r| r.starts_with("bad_function")));
    assert!(rep.iter().any(|r| r.starts_with("global_missing")));
    assert_eq!(cond.value, 0);
}

#[test]
fn ae9d0_unknown_owner_ref() {
    let mut cond = ConditionItem { flags: 0, value: 0, function: 3, reference: Some(0x30) };
    let mut rep = Vec::new();
    let mut ev = Vec::new();
    init_condition_item(&mut cond, None, |_| true, |v| v,
        |_| None, |_| None, |_| "x".into(), &mut rep, &mut ev);
    assert!(rep[0].starts_with("ref_missing_unknown"));
}
