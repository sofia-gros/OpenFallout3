use crate::b020_havok::*;
use crate::b020_havok_class::*;
use std::cell::RefCell;

/// 転置コピー: [0][1] には入力 [1][0] が入る。
#[test]
fn matrix6_transposed_copy() {
    let mut input = [[[0.0; 12]; 2]; 2];
    input[1][0][0] = 7.0;
    input[0][1][0] = 9.0;
    let mut out = [[[0.0; 12]; 2]; 2];
    matrix6_set_from_transposed(&mut out, &input);
    assert_eq!(out[0][1][0], 7.0);
    assert_eq!(out[1][0][0], 9.0);
}

/// 積: カーネルが右列の先頭成分をそのまま返す恒等カーネルでは、
/// 出力は作業領域（左先頭×右）＋後半ブロックの和になる。
/// 左が全て 1、右が全て 2 の単純ケースで先頭成分を確認する。
#[test]
fn matrix6_multiply_uses_kernel_twice() {
    let source = [1.0f32; 48];
    let rhs = [2.0f32; 48];
    let mut dest = [0.0f32; 48];
    let calls = RefCell::new(0usize);
    matrix6_multiply(&mut dest, &source, &rhs, &|out, a, b| {
        *calls.borrow_mut() += 1;
        for k in 0..12 {
            out[k] = a[0] * b[k % 4];
        }
    });
    assert_eq!(*calls.borrow(), 8);
    assert_eq!(dest[0], 4.0);
}

/// 変換: 単位行列相当（対角のみ）では出力は入力の並べ替えになる。
/// 行 0,4,8 が x,y,z 係数を持つ行列で v=(1,2,3) を変換すると
/// 前半結果は (1,2,3) 相当になる。後半が 0 なら出力も同値。
#[test]
fn matrix6_transform_diagonal() {
    let mut m = [[0.0f32; 4]; 12];
    m[0] = [1.0, 0.0, 0.0, 0.0];
    m[1] = [0.0, 1.0, 0.0, 0.0];
    m[2] = [0.0, 0.0, 1.0, 0.0];
    let vectors = [[1.0, 2.0, 3.0, 0.0], [0.0, 0.0, 0.0, 0.0]];
    let out = matrix6_transform_vectors(&m, &vectors);
    assert_eq!(out[0], [1.0, 2.0, 3.0, 0.0]);
    assert_eq!(out[1], [0.0, 0.0, 0.0, 0.0]);
}

/// ビットオフセット: 記述子があれば基準＋ビットオフセット。
#[test]
fn bit_offset_from_descriptor() {
    let offset = init_bit_offset(100, &|_| {
        Some(MemberDescriptor { bit_offset: 5, element_count: 1 })
    }, "x");
    assert_eq!(offset, 105);
    let offset = init_bit_offset(100, &|_| None, "x");
    assert_eq!(offset, 0);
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
    fn write_parent_class(&mut self, token: u32) {
        self.log.push(format!("parent:{}", token));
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
            parent_chain: vec![],
        }],
        parent_token: None,
    };
    let mut archive = RecordingArchive { log: Vec::new() };
    write_class_to_stream(&record, &mut archive, &|_| MemberDescriptor::default());
    assert!(archive.log.contains(&"u16:19".to_string()));
    assert!(archive.log.contains(&"u16:7".to_string()));
    assert_eq!(archive.log.last().unwrap(), "finish");
}

/// エージェント生成: 制限未満なら生成、以上なら代替へ転送。
#[test]
fn box_agent_limit_gate() {
    let created = create_box_agent_or_fallback(
        1.0,
        4.0,
        4.0,
        1.0,
        77,
        &|_, _| {
            Some(SpawnedBoxAgent {
                size_field: 0,
                flag_field: 0,
                arg_token: 0,
                vtable_token: 0,
            })
        },
        &|_| {},
        &|| None,
    );
    let spawned = created.unwrap();
    assert_eq!(spawned.size_field, 0x50);
    assert_eq!(spawned.flag_field, 1);
    assert_eq!(spawned.arg_token, 77);
    let fallback = create_box_agent_or_fallback(
        5.0,
        4.0,
        4.0,
        1.0,
        77,
        &|_, _| None,
        &|_| {},
        &|| {
            Some(SpawnedBoxAgent {
                size_field: 1,
                flag_field: 0,
                arg_token: 0,
                vtable_token: 0,
            })
        },
    );
    assert_eq!(fallback.unwrap().size_field, 1);
}

/// 静的登録は (関数群, 1, 1)、予測フラグ真で登録される。
#[test]
fn static_agent_registration() {
    let seen = RefCell::new((0u32, 0u32));
    let funcs = register_static_collision_agent((1, 2, 3, 4), &|_f, a, b| {
        *seen.borrow_mut() = (a, b);
    });
    assert_eq!(*seen.borrow(), (1, 1));
    assert!(funcs.is_predictive);
    assert!(!funcs.is_flipped);
}
