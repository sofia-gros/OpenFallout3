use crate::reatk_b1_560000a::band_f_00562ac0::*;
use crate::reatk_b1_560000a::band_f_00565210::*;

#[test]
fn response_name_limits() {
    let mut out = String::new();
    build_response_name(Some("12345678"), Some("abcdefghijklmnopqrst"), &mut out);
    // 8 + 20 = 28 > 25; topic limit = 15 + (10-8) = 17
    assert_eq!(out, "12345678_abcdefghijklmnopq");
    build_response_name(Some("123456789012"), Some("abcdefghij"), &mut out);
    // sum 22 <= 25: no truncation at all
    assert_eq!(out, "123456789012_abcdefghij");
    build_response_name(Some("123456789012"), Some("abcdefghijklmnopqrst"), &mut out);
    // sum 32 > 25; quest > 10 -> quest truncated to 10, topic limit stays 15
    assert_eq!(out, "1234567890_abcdefghijklmno");
    build_response_name(None, Some("x"), &mut out);
    assert_eq!(out, "");
}

#[test]
fn insert_info_positions() {
    let arr = [Some(1), None, Some(3)];
    let mut reports = Vec::new();
    assert_eq!(insert_topic_info(true, true, 0, 0, &arr, None, &mut |v| reports.push(v)), Some(0));
    assert_eq!(insert_topic_info(true, true, 0xffffffff, 0xffff, &arr, None, &mut |v| reports.push(v)), Some(3));
    assert_eq!(insert_topic_info(true, true, 55, 2, &arr, Some((2, None)), &mut |v| reports.push(v)), Some(3));
    assert_eq!(insert_topic_info(true, true, 55, 2, &arr, None, &mut |v| reports.push(v)), Some(0));
    assert_eq!(reports, vec![55]);
    assert_eq!(insert_topic_info(false, true, 0, 0, &arr, None, &mut |v| reports.push(v)), None);
}
