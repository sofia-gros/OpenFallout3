use super::*;
use std::collections::VecDeque;

#[test]
fn indexed_array_reads_element() {
    let array = IndexedArray { values: [10, 11, 12, 13, 14, 15, 16, 17] };
    assert_eq!(array.value_at(3), 13);
}

#[test]
fn forwarding_owner_calls_inner() {
    let mut inner = InnerTarget::default();
    let mut owner = ForwardingOwner { inner: &mut inner };
    owner.forward_refresh();
    assert_eq!(owner.inner.call_count, 1);
}

#[test]
fn slot_value_or_zero_follows_presence() {
    assert_eq!(SlotOwner { slot: Some(ValueSlot { value: 9 }) }.slot_value_or_zero(), 9);
    assert_eq!(SlotOwner { slot: None }.slot_value_or_zero(), 0);
}

#[test]
fn nibble_field_extracts_bits_9_to_12() {
    assert_eq!(NibblePacked { flags: 0b1011 << 9 }.nibble_field(), 0b1011);
    assert_eq!(NibblePacked { flags: 0xffff_ffff }.nibble_field(), 15);
}

#[test]
fn wide_field_extracts_bits_13_to_26() {
    assert_eq!(WidePacked { packed: 0x1234 << 13 }.wide_field(), 0x1234);
    assert_eq!(WidePacked { packed: 0xffff_ffff }.wide_field(), 0x3fff);
}

#[test]
fn self_release_only_when_low_flag_set() {
    let mut memory = MemorySeam::default();
    let mut object = SelfReleasing { id: 5, init_calls: 0 };
    object.initialise_and_maybe_release(0, &mut memory);
    assert!(memory.released.is_empty());
    object.initialise_and_maybe_release(1, &mut memory);
    assert_eq!(memory.released, vec![5]);
    assert_eq!(object.init_calls, 2);
}

#[test]
fn reset_action_notifies_then_resets() {
    let globals = ResetGlobals {
        world_flagged: false,
        menu_active: false,
        default_vector: Vec3 { x: 1.0, y: 2.0, z: 3.0 },
    };
    let mut owner = ActionOwner {
        target: Some(NotifyTarget::default()),
        index: 42,
        vector: Vec3 { x: 4.0, y: 5.0, z: 6.0 },
        active: 1,
        scale_calls: Vec::new(),
    };
    owner.reset_action(&globals);
    assert_eq!(owner.target.as_ref().unwrap().notifications, vec![(42, 0)]);
    assert_eq!(owner.index, 127);
    assert_eq!(owner.active, 0);
    assert_eq!(owner.vector, globals.default_vector);
    assert_eq!(owner.scale_calls, vec![0.0]);
}

#[test]
fn reset_action_suppressed_by_world_flag() {
    let globals = ResetGlobals {
        world_flagged: true,
        menu_active: false,
        default_vector: Vec3::default(),
    };
    let mut owner = ActionOwner {
        target: Some(NotifyTarget::default()),
        index: 3,
        vector: Vec3::default(),
        active: 1,
        scale_calls: Vec::new(),
    };
    owner.reset_action(&globals);
    assert!(owner.target.as_ref().unwrap().notifications.is_empty());
    assert_eq!(owner.index, 127);
}

#[test]
fn array_growth_doubles_then_extends() {
    let mut array = GrowableArray::default();
    assert_eq!(array.append_slot(), 0);
    assert_eq!(array.reserved_size, 4);
    assert!(array.buffer_allocated);
    for _ in 0..3 {
        array.append_slot();
    }
    assert_eq!(array.append_slot(), 4);
    assert_eq!(array.reallocations, vec![(8, 4)]);
    let mut big = GrowableArray { logical_size: 0x401, reserved_size: 0x401, ..Default::default() };
    big.append_slot();
    assert_eq!(big.reallocations, vec![(0x801, 0x401)]);
}

#[test]
fn save_entry_writes_in_trace_order() {
    let mut stream = SaveStream {
        owner: Some(EntryOwner {
            resolver: Some(Resolver {
                id_by_ref: vec![(100, 55, 777)],
                ref_by_id: vec![],
            }),
        }),
        ..Default::default()
    };
    let entry = SaveEntry { form: 100, reference: 55, word: 12, bytes: [1, 2, 3, 4, 5, 6] };
    entry.save(&mut stream);
    assert_eq!(stream.form_writes, vec![(100, 0)]);
    assert_eq!(stream.byte_writes[0], (777, 4, 0));
    assert_eq!(stream.byte_writes[1], (12, 4, 0));
    assert_eq!(stream.byte_writes[2], (1, 1, 0));
    assert_eq!(stream.byte_writes.len(), 8);
}

#[test]
fn save_entry_without_reference_writes_minus_one() {
    let mut stream = SaveStream::default();
    let entry = SaveEntry { form: 1, reference: 0, word: 0, bytes: [0; 6] };
    entry.save(&mut stream);
    assert_eq!(stream.byte_writes[0], (-1, 4, 0));
}

#[test]
fn load_entry_reads_in_trace_order() {
    let mut stream = LoadStream {
        form_value: 100,
        values: VecDeque::from(vec![777, 12, 1, 2, 3, 4, 5, 6]),
        owner: Some(EntryOwner {
            resolver: Some(Resolver {
                id_by_ref: vec![],
                ref_by_id: vec![(100, 777, 55)],
            }),
        }),
    };
    let mut entry = SaveEntry::default();
    entry.load(&mut stream);
    assert_eq!(entry, SaveEntry { form: 100, reference: 55, word: 12, bytes: [1, 2, 3, 4, 5, 6] });
}

#[test]
fn load_entry_with_minus_one_id_skips_resolution() {
    let mut stream = LoadStream {
        form_value: 7,
        values: VecDeque::from(vec![-1, 3, 9, 9, 9, 9, 9, 9]),
        owner: None,
    };
    let mut entry = SaveEntry::default();
    entry.load(&mut stream);
    assert_eq!(entry.reference, 0);
    assert_eq!(entry.word, 3);
}

#[test]
fn sweep_removes_all_matching_keys() {
    let mut memory = MemorySeam::default();
    let mut owner = SweepOwner {
        slot_a: Some(Keyed { key: 5, id: 1 }),
        slot_b: Some(Keyed { key: 6, id: 2 }),
        list_a: vec![
            Keyed { key: 5, id: 3 },
            Keyed { key: 7, id: 4 },
            Keyed { key: 5, id: 5 },
        ],
        single: Some(Keyed { key: 5, id: 6 }),
        list_b: vec![
            Keyed { key: 5, id: 7 },
            Keyed { key: 5, id: 8 },
            Keyed { key: 9, id: 9 },
        ],
    };
    owner.remove_by_key(5, &mut memory);
    assert!(owner.slot_a.is_none());
    assert!(owner.slot_b.is_some());
    assert_eq!(owner.list_a, vec![Keyed { key: 7, id: 4 }]);
    assert!(owner.single.is_none());
    assert_eq!(owner.list_b, vec![Keyed { key: 9, id: 9 }]);
    assert_eq!(memory.released, vec![1, 3, 5]);
}
