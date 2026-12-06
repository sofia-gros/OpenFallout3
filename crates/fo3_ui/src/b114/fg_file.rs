//! FaceGen-style binary file readers/writers. The actual element transfer,
//! the severity report, and the close operation are named seams; the
//! branching around them is the behaviour modelled here.

/// Seams for a buffered reader: `read_elements` performs the element read
/// (returning whether the full count was read), `report` emits a severity
/// message with the file name, `close` releases the source.
pub struct ReaderSeams<'a> {
    pub read_elements: &'a mut dyn FnMut(usize, usize) -> bool,
    pub report: &'a mut dyn FnMut(i32, &str),
    pub close: &'a mut dyn FnMut(),
}

/// Buffered read: fails immediately when there is no raw source; on a short
/// read it reports severity 1, closes, and fails. Note the swapped argument
/// order at the seam: the element size passed is 1 and the count is
/// size * count.
pub fn buffered_read(
    has_raw: bool,
    name: &str,
    size: u32,
    count: u32,
    seams: &mut ReaderSeams,
) -> bool {
    if !has_raw {
        return false;
    }
    if !(seams.read_elements)(1, (size * count) as usize) {
        (seams.report)(1, name);
        (seams.close)();
        return false;
    }
    true
}

/// Plain file read: fails when no file is open; on a short read it reports
/// severity 1, closes, and fails. Element size and count pass through
/// unchanged.
pub fn file_read(
    has_file: bool,
    name: &str,
    size: u32,
    count: u32,
    seams: &mut ReaderSeams,
) -> bool {
    if !has_file {
        return false;
    }
    if !(seams.read_elements)(size as usize, count as usize) {
        (seams.report)(1, name);
        (seams.close)();
        return false;
    }
    true
}

/// Plain file write: when a file is open and the full count is written it
/// succeeds; on a short write it reports severity 6, closes the file,
/// clears the name, and drops the handle. With no file it fails silently.
pub struct FileWriter {
    pub has_file: bool,
    pub name: String,
}

pub fn file_write(
    writer: &mut FileWriter,
    size: u32,
    count: u32,
    write_elements: &mut dyn FnMut(usize, usize) -> usize,
    report: &mut dyn FnMut(i32, &str),
    close: &mut dyn FnMut(),
) -> bool {
    if writer.has_file {
        if write_elements(size as usize, count as usize) != count as usize {
            report(6, &writer.name);
            if writer.has_file {
                close();
            }
            writer.name = String::new();
            writer.has_file = false;
        } else {
            return true;
        }
    }
    false
}

/// Binary-file name holder construction: the name must be exactly 8 bytes;
/// any other length triggers the assertion seam with the source line 0x22.
/// Afterwards field 0x3c is zeroed and name byte 5 is forced to '0'.
pub fn binary_file_name(
    input: &[u8],
    assert_fail: &mut dyn FnMut(&str, i32),
) -> (Vec<u8>, i32) {
    let mut name = input.to_vec();
    if name.len() != 8 {
        assert_fail("c:\\_Fallout3\\Platforms\\Common\\Code\\SDK\\FaceGen\\binaryFile.cpp", 0x22);
    }
    let field3c = 0;
    if name.len() > 5 {
        name[5] = b'0';
    }
    (name, field3c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffered_read_paths() {
        use std::cell::Cell;
        let mut reports: Vec<String> = Vec::new();
        let closes = Cell::new(0);
        let ok = Cell::new(true);
        {
            let mut seams = ReaderSeams {
                read_elements: &mut |size, count| {
                    assert_eq!((size, count), (1, 24));
                    ok.get()
                },
                report: &mut |sev, name| reports.push(format!("{sev}:{name}")),
                close: &mut || closes.set(closes.get() + 1),
            };
            assert!(!buffered_read(false, "f", 4, 6, &mut seams));
            assert!(buffered_read(true, "f", 4, 6, &mut seams));
            ok.set(false);
            assert!(!buffered_read(true, "f", 4, 6, &mut seams));
        }
        assert_eq!(reports, vec!["1:f".to_string()]);
        assert_eq!(closes.get(), 1);
    }

    #[test]
    fn file_write_short_write_closes_and_clears() {
        let mut w = FileWriter { has_file: true, name: "out".into() };
        let mut reports = Vec::new();
        let mut closes = 0;
        let result = file_write(
            &mut w,
            4,
            3,
            &mut |_, _| 2,
            &mut |sev, name| reports.push(format!("{sev}:{name}")),
            &mut || closes += 1,
        );
        assert!(!result);
        assert!(!w.has_file);
        assert_eq!(w.name, "");
        assert_eq!(reports, vec!["6:out".to_string()]);
        assert_eq!(closes, 1);
        let mut w2 = FileWriter { has_file: true, name: "ok".into() };
        assert!(file_write(&mut w2, 4, 3, &mut |_, _| 3, &mut |_, _| {}, &mut || {}));
        let mut w3 = FileWriter { has_file: false, name: "x".into() };
        assert!(!file_write(&mut w3, 1, 1, &mut |_, _| 1, &mut |_, _| {}, &mut || {}));
    }

    #[test]
    fn binary_name_rules() {
        let mut asserts = Vec::new();
        let (name, f) = binary_file_name(b"abcdefgh", &mut |file, line| asserts.push((file.to_string(), line)));
        assert_eq!(name, b"abcde0gh".to_vec());
        assert_eq!(f, 0);
        assert!(asserts.is_empty());
        let (name2, _) = binary_file_name(b"abcdefghi", &mut |file, line| asserts.push((file.to_string(), line)));
        assert_eq!(name2[5], b'0');
        assert_eq!(asserts.len(), 1);
        assert_eq!(asserts[0].1, 0x22);
    }
}
