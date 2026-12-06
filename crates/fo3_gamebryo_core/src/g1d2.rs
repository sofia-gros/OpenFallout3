use crate::g1d::{MeshFlagHost, mesh_read_40c0, flare_read_be370, collision_read_89c0, Flare, TreeMesh};
// Group g1d2: LOD settings reader, basename, record-set reader.
// Evidence: 0x00ba3d80, 0x00ba3c00, 0x00bba060.
use crate::g1d::{ReaderHost, NamedRecord};

#[derive(Clone, Debug, Default)]
pub struct LodSettings {
    pub count: i32,
    pub near: f32,
    pub far: f32,
    pub bias: f32,
}

pub trait MessageHost {
    fn message(&self, id: u32) -> String; // seam: global message strings (lengths 18 / 50 in canon)
}

// 0x00ba3d80: LOD settings reader.
pub fn lod_settings_read_3d80<H: ReaderHost + MessageHost>(host: &mut H, o: &mut LodSettings) -> Result<(), String> {
    let mut tag = host.next_tag();
    loop {
        match tag {
            9002 => o.count = host.next_tag(),
            9003 => o.near = host.next_float(),
            9004 => o.far = host.next_float(),
            9009 => o.bias = host.next_float(),
            9005 => host.read_settings(),
            _ => return Err(host.message(1)),
        }
        if host.at_eof() {
            return Err(host.message(2));
        }
        tag = host.next_tag();
        if tag == 9001 {
            break;
        }
    }
    Ok(())
}

// 0x00ba3c00: file-name extraction (basename after last '/' or '\\').
pub fn basename_3c00(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut buf: Vec<u8> = bytes.to_vec();
    let n = s.len() as i32;
    let mut i = n - 1;
    while i >= 0 {
        let ch = bytes[i as usize];
        if ch == b'/' || ch == b'\\' {
            let mut k = 0usize;
            let mut j = i + 1;
            while j < n {
                buf[k] = bytes[j as usize];
                k += 1;
                j += 1;
            }
            buf.truncate(k);
            break;
        }
        i -= 1;
    }
    String::from_utf8_lossy(&buf).into_owned()
}

#[derive(Clone, Debug, Default)]
pub struct RecordOwner {
    pub f28: i32,
    pub f2c: i32,
    pub f30: i32,
    pub f34: i32,
    pub f38: i32,
    pub f3c: bool,
    pub f50: i32,
    pub f54: f32,
    pub f58: f32,
    pub f5c: f32,
    pub f60: f32,
    pub f64: i32,
    pub f68: i32,
}

// 0x00bba060: record-set reader.
pub fn record_read_a060<H: ReaderHost>(host: &mut H, o: &mut RecordOwner) -> Result<(), String> {
    let mut token = host.next_tag();
    loop {
        match token {
            0x32ca => o.f38 = host.next_tag(),
            0x32cb => o.f28 = host.next_tag(),
            0x32cc => o.f2c = host.next_tag(),
            0x32cd => {
                let id = host.load_object();
                host.load_geometry(id);
            }
            0x32ce => o.f34 = host.next_tag(),
            0x32cf => o.f3c = host.next_bool(),
            0x32d1 => o.f50 = host.next_tag(),
            0x32d2 => o.f54 = host.next_float(),
            0x32d3 => o.f58 = host.next_float(),
            0x32d4 => o.f5c = host.next_float(),
            0x32d5 => o.f60 = host.next_float(),
            0x32d0 => {
                host.begin_records();
                let count = host.next_tag();
                for _ in 0..count {
                    let mut rec = NamedRecord::new();
                    host.next_tag(); // inner block open tag (value unused in canon)
                    let mut inner = host.next_tag();
                    loop {
                        match inner {
                            0x36b2 => {
                                let s = host.next_string();
                                rec.name = host.basename(&s);
                            }
                            0x36b3 => rec.a = host.next_float(),
                            0x36b4 => rec.b = host.next_float(),
                            0x36b5 => rec.c = host.next_float(),
                            0x36b6 => rec.d = host.next_float(),
                            _ => return Err(host.format_error(1, inner)),
                        }
                        inner = host.next_tag();
                        if inner == 0x36b1 {
                            break;
                        }
                    }
                    host.push_record(&rec);
                }
            }
            0x36b7 => o.f64 = host.next_tag(),
            0x36b8 => o.f68 = host.next_tag(),
            _ => return Err(host.format_error(2, token)),
        }
        token = host.next_tag();
        if token == 0x32c9 {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[derive(Default)]
    struct Script {
        tags: VecDeque<i32>,
        floats: VecDeque<f32>,
        bools: VecDeque<bool>,
        strings: VecDeque<String>,
        records: Vec<NamedRecord>,
        settings_read: usize,
    }
    impl ReaderHost for Script {
        fn next_tag(&mut self) -> i32 { self.tags.pop_front().unwrap_or(0) }
        fn next_float(&mut self) -> f32 { self.floats.pop_front().unwrap_or(0.0) }
        fn next_bool(&mut self) -> bool { self.bools.pop_front().unwrap_or(false) }
        fn next_string(&mut self) -> String { self.strings.pop_front().unwrap_or_default() }
        fn at_eof(&self) -> bool { false }
        fn basename(&self, s: &str) -> String { basename_3c00(s) }
        fn read_settings(&mut self) { self.settings_read += 1; }
        fn load_object(&mut self) -> u32 { 42 }
        fn load_geometry(&mut self, _id: u32) {}
        fn begin_records(&mut self) { self.records.clear(); }
        fn push_record(&mut self, rec: &NamedRecord) { self.records.push(rec.clone()); }
        fn format_error(&self, fmt_id: u32, token: i32) -> String { format!("fmt{fmt_id}:{token}") }
    }
    impl MeshFlagHost for Script {
        fn negate_odd(&self) -> bool { false }
    }
    impl MessageHost for Script {
        fn message(&self, id: u32) -> String { format!("msg{id}") }
    }

    #[test]
    fn basename_cases() {
        assert_eq!(basename_3c00("a/b/c.txt"), "c.txt");
        assert_eq!(basename_3c00("noslash"), "noslash");
        assert_eq!(basename_3c00("a/b/"), "");
        assert_eq!(basename_3c00("a\\b\\x"), "x");
    }

    #[test]
    fn mesh_read_happy() {
        let mut h = Script::default();
        h.tags = VecDeque::from(vec![0x2712, 1, 0x2716, 0x2711]);
        h.floats = VecDeque::from(vec![1.0f32; 8]);
        h.bools = VecDeque::from(vec![true]);
        let (mut c, mut d) = (false, false);
        let m = mesh_read_40c0(&mut h, &mut c, &mut d).unwrap();
        assert_eq!(m.count00, 1);
        assert_eq!(m.values04.len(), 8);
        assert!(d);
    }

    #[test]
    fn mesh_read_bad_tag() {
        let mut h = Script::default();
        h.tags = VecDeque::from(vec![0x9999]);
        let (mut c, mut d) = (false, false);
        assert!(mesh_read_40c0(&mut h, &mut c, &mut d).is_err());
    }

    #[test]
    fn flare_and_collision() {
        let mut h = Script::default();
        let mut tags = vec![];
        for t in [0x3e82, 0x3e83, 0x3e84, 0x3e85, 0x3e86, 0x3e87, 0x3e88, 0x3e89, 0x3e8a, 0x3e8b, 0x3e8c] {
            tags.push(t);
            if t == 0x3e83 { tags.push(7); }
        }
        tags.push(0x3e81);
        h.tags = VecDeque::from(tags);
        h.floats = VecDeque::from(vec![2.0f32; 10]);
        let mut fl = vec![Flare::default()];
        flare_read_be370(&mut h, &mut fl).unwrap();
        assert_eq!(fl[0].f28, 7);
        assert_eq!(fl[0].f24, 2.0);

        let mut h2 = Script::default();
        h2.tags = VecDeque::from(vec![0x2ee3, 0x2ee1]);
        h2.floats = VecDeque::from(vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        let shapes = collision_read_89c0(&mut h2).unwrap();
        assert_eq!(shapes.len(), 1);
        assert_eq!(shapes[0].kind, 1);
        assert_eq!(shapes[0].b, [4.0, 5.0, 0.0]);
    }

    #[test]
    fn lod_settings_and_records() {
        let mut h = Script::default();
        h.tags = VecDeque::from(vec![9002, 5, 9003, 9005, 9001]);
        h.floats = VecDeque::from(vec![3.5]);
        let mut o = LodSettings::default();
        lod_settings_read_3d80(&mut h, &mut o).unwrap();
        assert_eq!(o.count, 5);
        assert_eq!(o.near, 3.5);
        assert_eq!(h.settings_read, 1);
    }
}
