//! Module b01: small control functions (attach gate, accept gate, index step).

// ---- v007f2470: when the flag argument is set and the held count is
// positive, fetch the linked object; if it exists and its check seam passes,
// attach it through the holder seam and return. Every other path sets the
// holder flag to 1.
pub fn v007f2470(flag_arg: bool, held_count: i32, linked_check: Option<bool>, log: &mut Vec<String>) {
    if flag_arg && held_count > 0 {
        if let Some(true) = linked_check {
            log.push("attach".into());
            return;
        }
    }
    log.push("set_flag1".into());
}

// ---- v007ef220: accept test. Only states 0 and 4 enter the body. Inside:
// the kind seam is queried; kinds 12..=13 reject. A missing inner object
// accepts. A failing inner check rejects. Without the flag argument the
// test accepts here. A missing thing, or a thing whose field equals 3,
// accepts; otherwise the register seam runs. All paths return the verdict.
pub fn v007ef220(
    state: i32,
    kind: u32,
    inner_check: Option<bool>,
    flag: bool,
    thing_field: Option<i32>,
    log: &mut Vec<String>,
) -> bool {
    if state == 0 || state == 4 {
        log.push("kind".into());
        if (12..=13).contains(&kind) {
            return false;
        }
        let inner_ok = match inner_check {
            None => return true,
            Some(v) => v,
        };
        if !inner_ok {
            return false;
        }
        if !flag {
            return true;
        }
        match thing_field {
            None => return true,
            Some(3) => return true,
            Some(_) => {}
        }
        log.push("register".into());
    }
    true
}

// ---- v007e03c0: index-driven control step. State kept in the struct.
#[derive(Default)]
pub struct Ctl03c0 {
    pub state: i32,
    pub mark72: bool,
    pub flag70: bool,
    pub saved_index: u32,
}

pub fn v007e03c0(
    c: &mut Ctl03c0,
    index: u16,
    has_ref: bool,
    ref_check_ok: bool,
    last_entry: Option<(u32, bool, bool)>,
    list_count: u32,
    log: &mut Vec<String>,
) -> i32 {
    if index == 0 {
        c.state = 7;
        log.push("reset1".into());
        let six: i32 = 6;
        if c.state != six {
            if has_ref && !ref_check_ok {
                c.state = six;
            }
            c.mark72 = true;
        }
        if c.flag70 {
            c.mark72 = true;
        }
        c.flag70 = false;
        let result: i32 = 2;
        log.push("set_result".into());
        return result;
    }
    c.saved_index = index as u32;
    if let Some((flags, check_a, check_b)) = last_entry {
        if flags & 3 == 3 {
            if check_a || check_b {
                log.push("pop".into());
                return 1;
            }
            c.state = 7;
            log.push("reset1".into());
            log.push("aux".into());
            return 2;
        }
    }
    let n = list_count;
    if (index as u32) >= n.wrapping_sub(1) {
        log.push("aux".into());
    }
    0
}
