//! m06 のテスト。期待値は実装前に原典トレースだけから書いた。
use crate::reatk_b1_420000::m06::*;

#[test]
fn registered_object_ctor_trace() {
    let mut counter = 41;
    let mut inserts: Vec<(String, u32, u32)> = Vec::new();
    let obj = RegisteredObject::new("sword", 77, 5, &mut counter, &mut |name, this, mode| {
        inserts.push((name.to_string(), this, mode));
        true
    });
    assert_eq!(counter, 42);
    assert_eq!(obj.references, 0);
    assert_eq!(obj.name, "sword");
    assert_eq!(obj.payload, 77);
    assert!(obj.registered);
    assert!(!obj.active);
    assert_eq!(inserts, vec![("sword".to_string(), 5, 0)]);
}

#[test]
fn release_owner_trace() {
    // unk11=0 かつ unk10!=0: 警告→vf14→解放→vf00 の順
    let mut events: Vec<(&str, u32)> = Vec::new();
    let owner = ReleaseOwner { field_08: 500, field_0c: 600, field_10: 700, field_11: 0 };
    release_owner(&owner, &mut |kind, v| events.push((kind, v)));
    assert_eq!(
        events,
        vec![("guard_enter", 0), ("warn", 500), ("vf14", 500), ("free", 500), ("vf00", 600), ("guard_exit", 0)]
    );
    // unk10=0: 警告も vf14 も無いが解放は常に行われる
    let mut events2: Vec<(&str, u32)> = Vec::new();
    let owner2 = ReleaseOwner { field_08: 500, field_0c: 0, field_10: 0, field_11: 0 };
    release_owner(&owner2, &mut |kind, v| events2.push((kind, v)));
    assert_eq!(events2, vec![("guard_enter", 0), ("free", 500), ("guard_exit", 0)]);
    // unk11!=0: 警告は出ないが vf14 は呼ばれる
    let mut events3: Vec<(&str, u32)> = Vec::new();
    let owner3 = ReleaseOwner { field_08: 500, field_0c: 0, field_10: 700, field_11: 1 };
    release_owner(&owner3, &mut |kind, v| events3.push((kind, v)));
    assert_eq!(events3, vec![("guard_enter", 0), ("vf14", 500), ("free", 500), ("guard_exit", 0)]);
}

#[test]
fn arg_ctor_trace() {
    let x = ArgCtor::new(88, 1234);
    assert_eq!(x.base_arg, 1234);
    assert_eq!(x.field_30, 88);
    assert_eq!(x.field_34, false);
    assert_eq!(x.field_0c, 5);
}

#[test]
fn texture_release_trace() {
    // フラグ 1 が無く unk30 があれば (unk30, unk2C) で呼ぶ
    let mut calls: Vec<(&str, u32, u32)> = Vec::new();
    let mut o = TextureRelease { field_28: 10, field_2c: 20, field_30: 30, flags: 0 };
    texture_release(&mut o, &mut |kind, a, b| calls.push((kind, a, b)));
    assert_eq!(calls, vec![("load", 30, 20), ("v28", 0, 0)]);
    // unk2C が無く unk28 があれば (unk30, 0)
    let mut calls2: Vec<(&str, u32, u32)> = Vec::new();
    let mut o2 = TextureRelease { field_28: 10, field_2c: 0, field_30: 30, flags: 0 };
    texture_release(&mut o2, &mut |kind, a, b| calls2.push((kind, a, b)));
    assert_eq!(calls2, vec![("load", 30, 0), ("v28", 0, 0)]);
    // フラグ 4 と unk2C: フラグを消してから解放し、最後に v28
    let mut calls3: Vec<(&str, u32, u32)> = Vec::new();
    let mut o3 = TextureRelease { field_28: 0, field_2c: 20, field_30: 0, flags: 4 };
    texture_release(&mut o3, &mut |kind, a, b| calls3.push((kind, a, b)));
    assert_eq!(calls3, vec![("release", 20, 0), ("v28", 0, 0)]);
    assert_eq!(o3.flags, 0);
    // フラグ 1 があると load は呼ばれない
    let mut calls4: Vec<(&str, u32, u32)> = Vec::new();
    let mut o4 = TextureRelease { field_28: 10, field_2c: 0, field_30: 30, flags: 1 };
    texture_release(&mut o4, &mut |kind, a, b| calls4.push((kind, a, b)));
    assert_eq!(calls4, vec![("v28", 0, 0)]);
}

#[test]
fn queued_file_ctor_trace() {
    let mut events: Vec<(&str, i32)> = Vec::new();
    let q = QueuedFileCtor::new("tex.dds", 11, 22, true, false, &mut |kind, v| events.push((kind, v)));
    assert_eq!(q.base_arg, 11);
    assert_eq!(q.field_34, 0);
    assert_eq!(q.field_38, 22);
    assert_eq!(q.flags, 1);
    assert_eq!(events, vec![("set_name", 0), ("set_value", 0)]);
    let q2 = QueuedFileCtor::new("x", 0, 0, false, true, &mut |_, _| {});
    assert_eq!(q2.flags, 2);
}

#[test]
fn queued_model_ctor_trace() {
    let mut events: Vec<(&str, i32)> = Vec::new();
    let q = QueuedModelCtor::new(900, 555, 33, true, true, &mut |kind, v| events.push((kind, v)));
    assert_eq!(q.entry, 900);
    assert_eq!(q.form_type, 33);
    assert_eq!(q.source_name, 555);
    assert_eq!(q.flags, 3);
    assert_eq!(events, vec![("set_name", 555), ("set_value", 0)]);
}
