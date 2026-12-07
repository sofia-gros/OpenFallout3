//! Test expectations derived from the original traces BEFORE
//! implementation. Each expectation states only what the trace
//! computes: order of calls, condition order, iteration counts,
//! assignments and constants.

use std::cell::RefCell;
use fo3_bsa::wv_b24_m01_strings::*;
use fo3_bsa::wv_b24_m02_cleanup::*;
use fo3_bsa::wv_b24_m03_matrix::*;
use fo3_bsa::wv_b24_m04_heap::*;
use fo3_bsa::{Events, Matrix3};

// ---------- m01 ----------

#[test]
fn error_ctor_composes_system_text() {
    // 0x00ba3920: message + " [" + error text + "]" for a system
    // error; the number is read before the text conversion.
    let mut e: Events = Vec::new();
    let rec = construct_error("failed", true, 5, "denied", &mut e);
    assert_eq!(rec.message, "failed [denied]");
    assert_eq!(e[0], "error_number");
    assert_eq!(e[1], "error_text:5");
    let mut e2: Events = Vec::new();
    let rec2 = construct_error("failed", false, 5, "denied", &mut e2);
    assert_eq!(rec2.message, "failed []");
    assert_eq!(e2.len(), 1); // only the base ctor event
}

#[test]
fn derived_string_and_error_copy() {
    // 0x00ba37a0: param copy, base init, param destroy.
    let mut e: Events = Vec::new();
    let out = construct_derived_string("abc".to_string(), &mut e);
    assert_eq!(out, "abc");
    assert_eq!(e, vec!["param_copy", "base_init", "param_destroy"]);
    // 0x00ba3f00: base copy before message copy.
    let src = ErrorCopy {
        message: "m".to_string(),
    };
    let mut e2: Events = Vec::new();
    let copy = copy_error_record(&src, &mut e2);
    assert_eq!(copy, src);
    assert_eq!(e2, vec!["base_copy", "message_copy"]);
}

// ---------- m02 ----------

#[test]
fn release_data_frees_in_field_order() {
    // 0x00ba2fb0: free first, second, third (null store after each),
    // then the name tidy frees its heap block (reserved 20 >= 16).
    let mut data = ReleaseData {
        first: Some(11),
        second: Some(12),
        third: Some(13),
        name: GameString {
            heap: Some(14),
            size: 30,
            reserved: 20,
            first_byte: b'x',
        },
    };
    let mut e: Events = Vec::new();
    release_data(&mut data, &mut e);
    assert_eq!(e, vec!["heap_free:11", "heap_free:12", "heap_free:13", "heap_free:14"]);
    assert_eq!(data.name.reserved, 15);
    assert_eq!(data.name.size, 0);
    assert_eq!(data.name.first_byte, 0);
}

#[test]
fn token_loop_duplicates_until_end_token() {
    // 0x00ba31d0: token 0x4a3a duplicates the token text; the loop
    // ends when a freshly read token equals 0x4a39. A first token of
    // 0x4a39 still runs the body once (one more read).
    let input = TokenReadInput {
        tokens: vec![0x4a3a, 0x1111, 0x4a39],
        texts: vec![("hello".to_string(), true)],
    };
    let mut slot: Option<String> = None;
    let mut e: Events = Vec::new();
    read_text_element(&mut slot, &input, &mut e);
    assert_eq!(slot.as_deref(), Some("hello"));
    assert_eq!(
        e,
        vec![
            "next_token:19002",
            "token_text:hello",
            "duplicate:6",
            "temp_string_free",
            "next_token:4369",
            "next_token:19001"
        ]
    );
    let input2 = TokenReadInput {
        tokens: vec![0x4a39, 0x4a39],
        texts: vec![],
    };
    let mut e2: Events = Vec::new();
    read_text_element(&mut slot, &input2, &mut e2);
    assert_eq!(e2, vec!["next_token:19001", "next_token:19001"]);
}

#[test]
fn reset_string_tail_call() {
    // 0x00bbd770: slot set, heap freed at capacity >= 0x10, capacity
    // 0xf, then the tail reset call.
    let mut rec = ResetString {
        slot0: 0,
        alloc: Some(77),
        flag: 9,
        field_20: 5,
        capacity: 16,
    };
    let mut e: Events = Vec::new();
    reset_string(&mut rec, 4242, &mut e);
    assert_eq!(rec.slot0, 4242);
    assert_eq!(rec.capacity, 0xf);
    assert_eq!(rec.field_20, 0);
    assert_eq!(rec.flag, 0);
    assert_eq!(e, vec!["set_slot0", "heap_free:77", "tail_reset"]);
}

// ---------- m03 ----------

#[test]
fn rotate_z_builds_expected_rotation() {
    // 0x00bae210: 90 degrees with the standard divisor gives
    // [[0,1,0],[-1,0,0],[0,0,1]] (within float tolerance), and the
    // multiply seam receives (rotation, original).
    let captured = RefCell::new(Matrix3::default());
    let mut mul = |rot: &Matrix3, orig: &Matrix3| -> Matrix3 {
        *captured.borrow_mut() = *rot;
        *orig
    };
    let mut mat = Matrix3 { m: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0] };
    let mut e: Events = Vec::new();
    rotate_z(&mut mat, 90.0, 57.29577951308232, &mut mul, &mut e);
    let r = captured.borrow();
    let expect = [0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
    for i in 0..9 {
        assert!((r.m[i] - expect[i]).abs() < 0.001, "index {i}: {} vs {}", r.m[i], expect[i]);
    }
    assert_eq!(e, vec!["multiply"]);
}

#[test]
fn rotate_y_zero_angle_is_identity() {
    // 0x00ba9700: angle 0 -> cosine 1, sine 0.
    let captured = RefCell::new(Matrix3::default());
    let mut mul = |rot: &Matrix3, orig: &Matrix3| -> Matrix3 {
        *captured.borrow_mut() = *rot;
        *orig
    };
    let mut mat = Matrix3::default();
    let mut e: Events = Vec::new();
    rotate_y(&mut mat, 0.0, 57.29577951308232, &mut mul, &mut e);
    assert_eq!(
        captured.borrow().m,
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]
    );
}

// ---------- m04 ----------

fn entries(priorities: &[f32]) -> Vec<HeapEntry> {
    priorities
        .iter()
        .enumerate()
        .map(|(i, p)| HeapEntry {
            priority: *p,
            id: i as u32,
        })
        .collect()
}

#[test]
fn sift_down_then_up_trace() {
    // 0x00baabd0 + 0x00baa3e0 on [1,9,8,7,6,5,4], hole 0, bottom 7,
    // value priority 3: the hole walks 0 -> 2 -> 6 (pulling 8 then 4
    // up), then the value sifts up past both to position 0.
    let mut heap = entries(&[1.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0]);
    sift_down(&mut heap, 0, 7, HeapEntry {
        priority: 3.0,
        id: 99,
    });
    let prios: Vec<f32> = heap.iter().map(|h| h.priority).collect();
    assert_eq!(prios, vec![3.0, 9.0, 8.0, 7.0, 6.0, 5.0, 4.0]);
    assert_eq!(heap[0].id, 99);
    assert_eq!(heap[2].id, 2);
    assert_eq!(heap[6].id, 6);
}

#[test]
fn median_of_three_orders_middle() {
    // 0x00baab70 on priorities [3,1,2]: only the second test swaps.
    let mut e = entries(&[3.0, 1.0, 2.0]);
    median_of_three(&mut e, 0, 1, 2);
    let prios: Vec<f32> = e.iter().map(|h| h.priority).collect();
    assert_eq!(prios, vec![3.0, 2.0, 1.0]);
}

#[test]
fn ninther_small_range_single_median() {
    // 0x00baac90: 5 entries (difference 4 <= 40) -> one median call
    // on (0, mid, last).
    let mut e = entries(&[5.0, 4.0, 3.0, 2.0, 1.0]);
    ninther(&mut e, 2);
    assert_eq!(e[2].priority, 3.0);
    // 45 entries ascending: step = 45/8 = 5, four median calls run.
    // Hand-traced result: slot 5 ends at 40, slot 22 at 23, slot 39
    // at 6.
    let mut big: Vec<HeapEntry> = (0..45)
        .map(|i| HeapEntry {
            priority: (i + 1) as f32,
            id: i,
        })
        .collect();
    ninther(&mut big, 22);
    assert_eq!(big[5].priority, 40.0);
    assert_eq!(big[22].priority, 23.0);
    assert_eq!(big[39].priority, 6.0);
}
