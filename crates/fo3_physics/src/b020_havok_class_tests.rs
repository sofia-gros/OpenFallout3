// b020_havok_class tests (PC-layout transplant, MG-30): the hkclass
// tests extracted verbatim from the vv-45 clone's combined
// b020_havok_tests.rs @ 0461700 (the combined file also covers the
// b020_havok module, which is not part of this job). Test bodies are
// unmodified; only the use lines are narrowed to b020_havok_class.
use crate::b020_havok_class::*;
use std::cell::RefCell;

/// ビットオフセット: 記述子があれば基準＋ビットオフセット。
/// 引きは 1 度だけ行われ、記述子は保持されて返る。
#[test]
fn bit_offset_from_descriptor() {
    let calls = RefCell::new(0usize);
    let (offset, stored) = init_bit_offset(100, &|_| {
        *calls.borrow_mut() += 1;
        Some(MemberDescriptor { bit_offset: 5, element_count: 1 })
    }, "x");
    assert_eq!(offset, 105);
    assert_eq!(stored, Some(MemberDescriptor { bit_offset: 5, element_count: 1 }));
    assert_eq!(*calls.borrow(), 1);
    let (offset, stored) = init_bit_offset(100, &|_| None, "x");
    assert_eq!(offset, 0);
    assert_eq!(stored, None);
}

/// 変体設定: 要素数 0x40 以下なら複写し 0、超過なら 1。
#[test]
fn variant_set_data_bounds() {
    let mut v = VariantModel { type_token: 0, data: Vec::new() };
    let src = [9u8; 4];
    let r = variant_set_data(&mut v, &src, 3, &|_| MemberDescriptor {
        bit_offset: 0,
        element_count: 4,
    });
    assert_eq!(r, 0);
    assert_eq!(v.data, vec![9, 9, 9, 9]);
    let r = variant_set_data(&mut v, &src, 3, &|_| MemberDescriptor {
        bit_offset: 0,
        element_count: 0x41,
    });
    assert_eq!(r, 1);
}

struct RecordingArchive {
    log: Vec<String>,
}
impl ClassArchive for RecordingArchive {
    fn init(&mut self, swap: bool) {
        self.log.push(format!("init:{}", swap));
    }
    fn write_int(&mut self, value: i32) {
        self.log.push(format!("int:{}", value));
    }
    fn write_u16(&mut self, value: u16) {
        self.log.push(format!("u16:{}", value));
    }
    fn write_name(&mut self, name: &str) {
        self.log.push(format!("name:{}", name));
    }
    fn write_enum(&mut self, token: u32) {
        self.log.push(format!("enum:{}", token));
    }
    fn finish(&mut self) {
        self.log.push("finish".to_string());
    }
}

/// クラス書き出し: フラグ 0x400 を持つメンバは型が 0x13 へ替わり、
/// 代替型として元の副型が出力される。
#[test]
fn write_class_alt_type() {
    let record = ClassRecord {
        num_interfaces: 0,
        enums: vec![],
        members: vec![MemberRecord {
            name: "m".to_string(),
            member_type: 5,
            subtype: 7,
            array_size: 1,
            flags: 0x400,
            class_token: None,
            class_enum_token: None,
        }],
        parent_token: None,
    };
    let mut archive = RecordingArchive { log: Vec::new() };
    write_class_to_stream(&record, &mut archive, &|_| MemberDescriptor::default(), &|_| None, &|_| None);
    assert_eq!(archive.log.first().unwrap(), "init:false");
    assert!(archive.log.contains(&"u16:19".to_string()));
    assert!(archive.log.contains(&"u16:7".to_string()));
    assert_eq!(archive.log.last().unwrap(), "finish");
}

/// クラス書き出しの再帰: メンバのクラスへ書き出し全体を再帰
/// 適用し、基底取得で親へ進む。2 段チェーン（子のクラス→その
/// 親→終端）の出力順と取得回数（クラス取得 1 度、基底取得は
/// 終端の空取得を含む 2 度）を固定する。
#[test]
fn write_class_recurses_member_class_then_parents() {
    let leaf_member = MemberRecord {
        name: "leafmember".to_string(),
        member_type: 5,
        subtype: 0,
        array_size: 1,
        flags: 0,
        class_token: None,
        class_enum_token: None,
    };
    let child_class = ClassRecord {
        num_interfaces: 3,
        enums: vec![31],
        members: vec![leaf_member],
        parent_token: Some(202),
    };
    let root_class = ClassRecord { num_interfaces: 4, enums: vec![], members: vec![], parent_token: None };
    let outer = ClassRecord {
        num_interfaces: 1,
        enums: vec![11],
        members: vec![MemberRecord {
            name: "outer".to_string(),
            member_type: 5,
            subtype: 0,
            array_size: 1,
            flags: 0,
            class_token: Some(101),
            class_enum_token: None,
        }],
        parent_token: None,
    };
    let class_calls = RefCell::new(0usize);
    let parent_calls = RefCell::new(0usize);
    let member_class = |m: &MemberRecord| {
        *class_calls.borrow_mut() += 1;
        if m.class_token == Some(101) { Some(child_class.clone()) } else { None }
    };
    let parent_class = |c: &ClassRecord| {
        *parent_calls.borrow_mut() += 1;
        if c.parent_token == Some(202) { Some(root_class.clone()) } else { None }
    };
    let mut archive = RecordingArchive { log: Vec::new() };
    write_class_to_stream(
        &outer,
        &mut archive,
        &|_| MemberDescriptor::default(),
        &member_class,
        &parent_class,
    );
    let expected: Vec<String> = [
        "init:false", "int:1", "enum:11", "int:1",
        "init:false", "int:3", "enum:31", "int:1",
        "name:leafmember", "u16:5", "u16:0", "u16:1", "u16:0", "int:1", "finish",
        "init:false", "int:4", "int:0", "int:0", "finish",
        "name:outer", "u16:5", "u16:0", "u16:1", "u16:0", "int:1", "finish",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    assert_eq!(archive.log, expected);
    assert_eq!(*class_calls.borrow(), 1);
    assert_eq!(*parent_calls.borrow(), 2);
}

/// クラス書き出しの再帰ガード: 型 0x14 のメンバと所属クラスを
/// 持たないメンバでは、クラス取得も基底取得も呼ばれない。
#[test]
fn write_class_recursion_guard_skips_getters() {
    let calls = RefCell::new(0usize);
    let getter = |_: &MemberRecord| {
        *calls.borrow_mut() += 1;
        None
    };
    let parent_getter = |_: &ClassRecord| {
        *calls.borrow_mut() += 10;
        None
    };
    for member_type in [0x14u16, 5u16] {
        let record = ClassRecord {
            num_interfaces: 0,
            enums: vec![],
            members: vec![MemberRecord {
                name: "m".to_string(),
                member_type,
                subtype: 0,
                array_size: 0,
                flags: 0,
                class_token: if member_type == 0x14 { Some(101) } else { None },
                class_enum_token: None,
            }],
            parent_token: None,
        };
        let mut archive = RecordingArchive { log: Vec::new() };
        write_class_to_stream(
            &record,
            &mut archive,
            &|_| MemberDescriptor::default(),
            &getter,
            &parent_getter,
        );
        assert_eq!(archive.log.iter().filter(|e| *e == "init:false").count(), 1);
    }
    assert_eq!(*calls.borrow(), 0);
}

/// 署名計算: ローカル限定が無ければ基底までたどり、基底取得と
/// 終端取得は各 1 度。フラグ 1 では自クラスだけで止まる。
#[test]
fn class_signature_walks_parents_once_each() {
    let leaf = ClassRecord { num_interfaces: 0, enums: vec![], members: vec![], parent_token: None };
    let root = ClassRecord { num_interfaces: 0, enums: vec![], members: vec![], parent_token: None };
    let classes = vec![leaf, root];
    let parent_calls = RefCell::new(0usize);
    let finish_calls = RefCell::new(0usize);
    let parent_of = |c: &ClassRecord| {
        *parent_calls.borrow_mut() += 1;
        if std::ptr::eq(c, &classes[0]) { Some(1) } else { None }
    };
    let finish = |crc: &u32| {
        *finish_calls.borrow_mut() += 1;
        *crc + 7
    };
    let sig = compute_class_signature(&classes, 0, 0, &|_, crc| *crc += 3, &parent_of, &finish);
    assert_eq!(sig, 13);
    assert_eq!(*parent_calls.borrow(), 2);
    assert_eq!(*finish_calls.borrow(), 1);
    let sig = compute_class_signature(&classes, 0, 1, &|_, crc| *crc += 3, &parent_of, &finish);
    assert_eq!(sig, 10);
    assert_eq!(*parent_calls.borrow(), 2);
    assert_eq!(*finish_calls.borrow(), 2);
}

/// メンバ値取得: 0x14 では型・データ・記述子の順に出力され、
/// 各シームは 1 度だけ呼ばれる。
#[test]
fn member_value_class_reference_single_calls() {
    let calls = RefCell::new((0usize, 0usize));
    let (mut desc, mut enum_value, mut out_type, mut out_data) = (0u32, 0i64, 0u8, 0u32);
    let outcome = get_member_value(
        0x14,
        42,
        &|| 0,
        &|| {
            calls.borrow_mut().0 += 1;
            99
        },
        &|| 0,
        &|| 0,
        &|_| 0,
        &mut desc,
        &mut enum_value,
        &mut out_type,
        &mut out_data,
    );
    assert_eq!(outcome, MemberValueOutcome::ClassReference);
    assert_eq!(out_type, 0x14);
    assert_eq!(out_data, 42);
    assert_eq!(desc, 99);
    assert_eq!(calls.borrow().0, 1);
    let (mut desc, mut enum_value, mut out_type, mut out_data) = (0u32, 0i64, 0u8, 0u32);
    let outcome = get_member_value(
        0x18,
        42,
        &|| 0,
        &|| 0,
        &|| {
            calls.borrow_mut().1 += 1;
            55
        },
        &|| {
            calls.borrow_mut().1 += 10;
            -3
        },
        &|_| 0,
        &mut desc,
        &mut enum_value,
        &mut out_type,
        &mut out_data,
    );
    assert_eq!(outcome, MemberValueOutcome::EnumValue);
    assert_eq!(enum_value, -3);
    assert_eq!(desc, 55);
    assert_eq!(out_type, 0x18);
    assert_eq!(calls.borrow().1, 11);
}

