use fo3_gamebryo_core::b058_crt_callbacks::*;
use fo3_gamebryo_core::b058_crt_callbacks2::*;

#[test]
fn register_once_only() {
    let mut r = CallbackRegistry::default();
    assert_eq!(register_float_keys(&mut r), 1);
    assert_eq!(register_float_keys(&mut r), 0);
    assert_eq!(r.sizes[&0x011f_375a], 0x10);
    assert_eq!(r.slots[&0x011f_3db8], Some("LoadFloatKeys"));
    assert_eq!(r.slots[&0x011f_3d28], None);
}

#[test]
fn register_calls_recorded() {
    let mut r = CallbackRegistry::default();
    assert_eq!(register_bezier_pos_keys(&mut r), 1);
    assert_eq!(r.register_calls, vec![(1, 2)]);
    assert_eq!(r.sizes[&0x011f_3760], 0x40);
}

#[test]
fn table_set_key_size() {
    let mut r = CallbackRegistry::default();
    assert_eq!(register_table_set(&mut r), 1);
    assert_eq!(r.table_key_size, Some(20));
    assert_eq!(r.table_slots[&(11, 4)], Some("Fn11"));
    assert_eq!(r.table_slots[&(7, 4)], None);
}

#[test]
fn all_registrars_return_one_then_zero() {
    let fns: Vec<fn(&mut CallbackRegistry) -> i32> = vec![
        register_float_keys, register_callback_set_b, register_bezier_pos_keys,
        register_table_set, register_elem36_keys, register_curve_ops,
        register_color_keys, register_elem72_keys, register_quat_keys,
        register_elem8_keys_a, register_vertex_records, register_callback_list,
        register_bezier76_keys, register_bezier_rot_keys, register_keyframe28_keys,
        register_byte_select_keys, register_payload_select_a, register_elem8_keys_b,
        register_payload_select_b,
    ];
    assert_eq!(fns.len(), 19);
    for f in fns {
        let mut r = CallbackRegistry::default();
        assert_eq!(f(&mut r), 1);
        assert_eq!(f(&mut r), 0);
    }
}
