//! Module group G: two drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.

// ---- 0x005b0340: stream block verification --------------------------------------
// Trace: result is always true. When the stream has data: read a 4-byte
// tag; if it is not 0x424c4f4b and a header exists, report variant 0 with
// line 1932 (canon dereferences the looked-up form's name unchecked —
// potential canon UB, the seam returns the name as a value). Record the
// cursor as base and read a 2-byte count. When the stream still has data:
// compare the cursor against count + base; over/under each report with
// line 2104, using header fields (variants 1/2) or the manager version
// (variants 3/4); equal reports nothing.
pub trait StreamVerifySeams {
    fn stream_has_data(&mut self) -> bool;
    fn read_u32(&mut self) -> u32;
    fn read_u16(&mut self) -> u16;
    fn cursor(&mut self) -> u32;
    fn header(&mut self) -> Option<(u32, u8, i32)>; // (form id, version, data size)
    fn form_name(&mut self, form: usize) -> u32;
    fn form_by_id(&mut self, id: u32) -> usize;
    fn manager_version(&mut self) -> u8;
    fn report(&mut self, variant: u32, line: u32, diff: u32, form_id: u32, name: u32, version: u32, size: i32);
}

// 0x005b0340
pub fn verify_stream_block<S: StreamVerifySeams>(seams: &mut S) -> bool {
    let mut count: u16 = 0;
    let mut base: u32 = 0;
    if seams.stream_has_data() {
        let blok = seams.read_u32();
        if blok != 0x424c4f4b {
            if let Some((form_id, version, size)) = seams.header() {
                let form = seams.form_by_id(form_id);
                let name = seams.form_name(form);
                seams.report(0, 1932, 0, form_id, name, version as u32, size);
            }
        }
        base = seams.cursor();
        count = seams.read_u16();
    }
    if seams.stream_has_data() {
        let cur4 = seams.cursor();
        let expected = count as u32 + base;
        if let Some((form_id, version, size)) = seams.header() {
            if cur4 > expected {
                let form = seams.form_by_id(form_id);
                let name = seams.form_name(form);
                seams.report(1, 2104, cur4 - expected, form_id, name, version as u32, size);
            } else if cur4 < expected {
                let form = seams.form_by_id(form_id);
                let name = seams.form_name(form);
                seams.report(2, 2104, expected - cur4, form_id, name, version as u32, size);
            }
        } else {
            if cur4 > expected {
                let v = seams.manager_version();
                seams.report(3, 2104, cur4 - expected, 0, 0, v as u32, 0);
            } else if cur4 < expected {
                let v = seams.manager_version();
                seams.report(4, 2104, expected - cur4, 0, 0, v as u32, 0);
            }
        }
    }
    true
}

