//! トレースだけから書いた期待値その2 (実装より先に作成)。

use fo3_gamebryo_core::reatk_b1_e0000::list_ops::*;
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn toggle_with_lock_order() {
    // 0x004e6210: target 無しなら何もしない。有れば lock→(on|off)→lock の順
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |ev: &str| l.borrow_mut().push(ev.to_string());
    toggle_with_lock(false, true, &seam);
    assert!(log.borrow().is_empty());
    toggle_with_lock(true, true, &seam);
    assert_eq!(
        *log.borrow(),
        vec!["lock".to_string(), "on".to_string(), "lock".to_string()]
    );
    log.borrow_mut().clear();
    toggle_with_lock(true, false, &seam);
    assert_eq!(
        *log.borrow(),
        vec!["lock".to_string(), "off".to_string(), "lock".to_string()]
    );
}

#[test]
fn notify_chain_calls_target_three_times() {
    // 0x004ebec0: member.set(n) → notify(0x40) → link target を
    // 条件判定・取得・notify 対象として計3回引く。target の member へ -1。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |ev: &str, v: i32| l.borrow_mut().push((ev.to_string(), v));
    notify_chain(3, Some(9), &seam);
    assert_eq!(
        *log.borrow(),
        vec![
            ("member_set".to_string(), 3),
            ("notify".to_string(), 0x40),
            ("get_target".to_string(), 0),
            ("get_target".to_string(), 0),
            ("target_member_set".to_string(), -1),
            ("get_target".to_string(), 0),
            ("target_notify".to_string(), 0x40),
        ]
    );
    log.borrow_mut().clear();
    notify_chain(3, None, &seam);
    assert_eq!(
        *log.borrow(),
        vec![
            ("member_set".to_string(), 3),
            ("notify".to_string(), 0x40),
            ("get_target".to_string(), 0),
        ]
    );
}

#[test]
fn propagate_flag_recursion() {
    // 0x004ed250: 子ごとに value = 自分の bit11。子自身の判定が真なら反転。
    // 子の bit11 と違えば set(value) して子へ再帰。null 子は飛ばす。
    // 構造: 0 -> [1, null, 2], 1 -> [3], 2 -> [], 3 -> []
    // flags: 0: bit11=1, 1: bit11=0 (判定 seam 真→反転で value=0? 親value=1, 反転→0... )
    // 親(0) value = bit11(0)=true。子1: 判定真なので value=!true=false。
    // 子1 の bit11=false と一致するので set も再帰もしない。
    // 子2: 判定偽なので value=true。子2 の bit11=false と違うので set(true) し再帰。
    let nodes = vec![
        PropNode { children: vec![Some(1), None, Some(2)], flag_bit11: true },
        PropNode { children: vec![Some(3)], flag_bit11: false },
        PropNode { children: vec![], flag_bit11: false },
        PropNode { children: vec![], flag_bit11: true },
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = log.clone();
    let seam = move |ev: &str, a: usize, b: bool| l.borrow_mut().push((ev.to_string(), a, b));
    // 判定 seam: ノード1だけ真
    let check = |idx: usize| idx == 1;
    propagate(&nodes, 0, &check, &seam);
    assert_eq!(*log.borrow(), vec![("set".to_string(), 2usize, true)]);
}
