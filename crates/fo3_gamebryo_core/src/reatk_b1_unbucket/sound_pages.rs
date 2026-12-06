// Sound form resolution, record pair query, list scan, page reporting, name compare.
// Hex addresses in comments are evidence anchors.

// 006bd5c0: false when object missing or both record fields are zero.
pub fn record_pair_bd5c0(record: Option<(i32, i32)>, first: &mut i32, second: &mut i32) -> bool {
    let (f, s) = match record {
        Some(r) => r,
        None => return false,
    };
    if f == 0 && s == 0 {
        return false;
    }
    *first = f;
    *second = s;
    true
}

pub struct ScanItem {
    pub present: bool,
    pub key_value: Option<u64>,
    pub flag: bool,
}
// 006b6dc0: scan list; match = item present, key equal, and (all or item flag).
pub fn list_contains_6dc0(items: &[ScanItem], key: u64, all: bool) -> bool {
    let mut result = false;
    for item in items {
        if result {
            break;
        }
        if item.present && item.key_value == Some(key) && (all || item.flag) {
            result = true;
        }
    }
    result
}

pub struct SoundForm {
    pub file_path: Option<String>,
    pub data_flags: u32,
}
pub struct EnvBd9c0 {
    pub form: Option<SoundForm>,
    pub handler_present: bool,
    pub extra_flags: u32,
    pub calls: Vec<&'static str>,
}
// 006bd9c0: resolve sound form into path/playback flags/form-out.
pub fn resolve_bd9c0(
    env: &mut EnvBd9c0,
    path: &mut Option<String>,
    playback_flags: &mut u32,
    form_out: &mut bool,
) -> bool {
    env.calls.push("lookup");
    let form = match &env.form {
        Some(f) => f,
        None => return false,
    };
    if path.is_none() {
        return false;
    }
    let data_flags = form.data_flags;
    *path = Some(form.file_path.clone().unwrap_or_default());
    env.calls.push("copy_path");
    if data_flags & 0x40 != 0 {
        *playback_flags = (*playback_flags & !2) | 1;
    } else if *playback_flags & 3 == 0 {
        *playback_flags = (*playback_flags & !1) | 2;
    }
    if data_flags & 1 != 0 {
        *playback_flags |= 0x40;
    }
    if data_flags & 0x800 != 0 {
        *playback_flags |= 0x8000000;
    }
    env.calls.push("extra_flags");
    *playback_flags |= env.extra_flags;
    *form_out = true;
    // Canon returns true on both handler-present and handler-absent paths.
    let _ = env.handler_present;
    true
}

// 006a0170: report page names in batches of five, comma-separated.
pub fn report_pages_a0170(names: &[String], reports: &mut Vec<String>, calls: &mut Vec<&'static str>) {
    calls.push("clear_tail");
    let count = names.len();
    let mut page = 0usize;
    while page < count {
        let mut buffer = String::new();
        for item in 0..5 {
            if item + page >= count {
                break;
            }
            buffer.push_str(&names[page + item]);
            if page + item + 1 < count {
                buffer.push_str(", ");
            }
        }
        reports.push(buffer);
        page += 5;
    }
}

pub struct ObjB7a70 {
    pub name_flags: u32,
    pub name: String,
    pub f1c: f32,
    pub f20: f32,
}
fn fmt_b7a70(o: &ObjB7a70) -> String {
    let a20 = if ((o.name_flags >> 7) as u8) & 1 != 0 { 1000.0f32 } else { o.f20 };
    let a1c = if ((o.name_flags >> 8) as u8) & 1 != 0 { 1000.0f32 } else { o.f1c };
    let name30: String = o.name.chars().take(30).collect();
    format!("A{}{:.1}{:.1}", name30, a1c, a20)
}
fn ascii_icmp(a: &str, b: &str) -> i32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0usize;
    loop {
        let ca = if i < a.len() { a[i].to_ascii_lowercase() } else { 0 };
        let cb = if i < b.len() { b[i].to_ascii_lowercase() } else { 0 };
        if ca != cb {
            return ca as i32 - cb as i32;
        }
        if ca == 0 {
            return 0;
        }
        i += 1;
    }
}
// 006b7a70: build both description strings and compare case-insensitively.
pub fn compare_b7a70(a: &ObjB7a70, b: &ObjB7a70) -> i32 {
    let buf1 = fmt_b7a70(a);
    let buf2 = fmt_b7a70(b);
    ascii_icmp(&buf1, &buf2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tbd5c0() {
        let (mut f, mut s) = (7, 8);
        assert!(!record_pair_bd5c0(None, &mut f, &mut s));
        assert_eq!((f, s), (7, 8));
        assert!(!record_pair_bd5c0(Some((0, 0)), &mut f, &mut s));
        assert!(record_pair_bd5c0(Some((0, 5)), &mut f, &mut s));
        assert_eq!((f, s), (0, 5));
    }
    #[test]
    fn t6dc0() {
        let items = vec![
            ScanItem { present: true, key_value: Some(3), flag: false },
            ScanItem { present: true, key_value: Some(9), flag: false },
        ];
        assert!(!list_contains_6dc0(&items, 9, false));
        assert!(list_contains_6dc0(&items, 9, true));
        assert!(!list_contains_6dc0(&items, 4, true));
        assert!(!list_contains_6dc0(&[], 9, true));
    }
    fn env_bd9(form: Option<SoundForm>) -> EnvBd9c0 {
        EnvBd9c0 { form, handler_present: false, extra_flags: 0, calls: vec![] }
    }
    #[test]
    fn tbd9c0() {
        let mut e = env_bd9(Some(SoundForm { file_path: None, data_flags: 0x40 }));
        let (mut p, mut fl, mut fo) = (Some(String::new()), 2u32, false);
        assert!(resolve_bd9c0(&mut e, &mut p, &mut fl, &mut fo));
        assert_eq!(p, Some(String::new()));
        assert_eq!(fl, 1);
        assert!(fo);
        let mut e = env_bd9(Some(SoundForm { file_path: Some("a.wav".into()), data_flags: 0 }));
        let (mut p, mut fl, mut fo) = (Some(String::new()), 0u32, false);
        assert!(resolve_bd9c0(&mut e, &mut p, &mut fl, &mut fo));
        assert_eq!(fl, 2);
        let mut e = env_bd9(Some(SoundForm { file_path: Some("a.wav".into()), data_flags: 0x801 }));
        e.extra_flags = 0x10;
        let (mut p, mut fl, mut fo) = (Some(String::new()), 1u32, false);
        assert!(resolve_bd9c0(&mut e, &mut p, &mut fl, &mut fo));
        assert_eq!(fl, 1 | 0x40 | 0x8000000 | 0x10);
        let mut e = env_bd9(None);
        let (mut p, mut fl, mut fo) = (Some(String::new()), 0u32, false);
        assert!(!resolve_bd9c0(&mut e, &mut p, &mut fl, &mut fo));
        let mut e = env_bd9(Some(SoundForm { file_path: Some("a".into()), data_flags: 0 }));
        let (mut p, mut fl, mut fo) = (None, 0u32, false);
        assert!(!resolve_bd9c0(&mut e, &mut p, &mut fl, &mut fo));
    }
    #[test]
    fn ta0170() {
        let names: Vec<String> = (0..6).map(|i| format!("p{}", i)).collect();
        let (mut r, mut c) = (vec![], vec![]);
        report_pages_a0170(&names, &mut r, &mut c);
        // Canon separator condition is global (a next name exists anywhere), so a full
        // batch keeps its trailing separator when further pages remain.
        assert_eq!(r, ["p0, p1, p2, p3, p4, ", "p5"]);
        let (mut r, mut c) = (vec![], vec![]);
        report_pages_a0170(&names[..5], &mut r, &mut c);
        assert_eq!(r, ["p0, p1, p2, p3, p4"]);
        let (mut r, mut c) = (vec![], vec![]);
        report_pages_a0170(&[], &mut r, &mut c);
        assert!(r.is_empty());
    }
    #[test]
    fn tb7a70() {
        let a = ObjB7a70 { name_flags: 0, name: "Sword".into(), f1c: 1.0, f20: 2.0 };
        let b = ObjB7a70 { name_flags: 0, name: "sword".into(), f1c: 1.0, f20: 2.0 };
        assert_eq!(compare_b7a70(&a, &b), 0);
        let c = ObjB7a70 { name_flags: 1 << 7, name: "Sword".into(), f1c: 1.0, f20: 2.0 };
        assert!(compare_b7a70(&c, &a) != 0);
        let d = ObjB7a70 { name_flags: 1 << 8, name: "Sword".into(), f1c: 9.0, f20: 2.0 };
        let e = ObjB7a70 { name_flags: 0, name: "Sword".into(), f1c: 1000.0, f20: 2.0 };
        assert_eq!(compare_b7a70(&d, &e), 0);
        let long = ObjB7a70 { name_flags: 0, name: "x".repeat(31), f1c: 0.0, f20: 0.0 };
        let exact = ObjB7a70 { name_flags: 0, name: "x".repeat(30), f1c: 0.0, f20: 0.0 };
        assert_eq!(compare_b7a70(&long, &exact), 0);
    }
}
