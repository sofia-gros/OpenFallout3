use fo3_script::nextwave_6e_b140::field_ops::*;

// 006e2a90: the input value is a float (binary: fld DWORD [eax+0x24] at
// 0x6e2a98), promoted to double and cast back to float — not an integer.
#[test]
fn vv142_float_source_or_global_takes_float_input() {
    assert_eq!(float_source_or_global(Some(2.5), 9.5), 2.5);
    assert_eq!(float_source_or_global(Some(0.1), 9.5), 0.1);
    assert_eq!(float_source_or_global(None, 9.5), 9.5);
}
