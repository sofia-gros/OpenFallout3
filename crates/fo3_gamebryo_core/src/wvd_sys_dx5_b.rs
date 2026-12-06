// Game-system family, part 2 (DX5): log reporting and the
// codex pair bodies. See sys_dx5.rs for the family note.

use crate::wvd_model::{seam_call, vdispatch, Obj, Seam};

/// 0x0056bbd0 - error report assembly: the message buffer (premise id
/// `msg_buf`) receives the prefix through the copy entry 0x00c007fc
/// (or its first byte is cleared), then the separator string premise
/// and the message through the append entry 0x00c00fcc. When the
/// handler's path buffer at +0x20 is non-empty, the report file is
/// located by searching the file string for the two marker premises
/// through 0x00c01ef0; a found marker rebuilds the report path in the
/// file buffer (premise id `file_buf`) from the handler path plus the
/// found tail, and a leading ".." in the file string rebuilds it
/// from the handler path plus the third marker premise plus the file
/// string from offset 3. Without a rebuilt path the file string and
/// line are used as-is. When the global log's report virtual (byte
/// offset 0x0c) returns 5, the handler's raise virtual (byte offset
/// 0x10) runs with (sound id, false).
#[allow(clippy::too_many_arguments)]
pub fn sys_56bbd0(
    seam: Seam,
    obj: &mut Obj,
    log: &mut Obj,
    msg_buf: &mut Obj,
    prefix_id: i64,
    sound_id: i64,
    message_id: i64,
    file_id: i64,
    line: i64,
    msg_buf_id: i64,
    file_buf_id: i64,
    separator_id: i64,
    marker_a_id: i64,
    marker_b_id: i64,
    marker_c_id: i64,
    sdk_path_id: i64,
    file_starts_dotdot: bool,
    file_tail_id: i64,
) {
    if prefix_id != 0 {
        seam_call(seam, 0x00c0_07fc, obj, &[msg_buf_id, 0x400, prefix_id]);
    } else {
        msg_buf.set_byte(0x00, 0);
    }
    if message_id != 0 {
        seam_call(seam, 0x00c0_0fcc, obj, &[msg_buf_id, 0x400, separator_id]);
        seam_call(seam, 0x00c0_0fcc, obj, &[msg_buf_id, 0x400, message_id]);
    }
    let mut line_no = line;
    let mut report_file = 0i64;
    if obj.byte(0x20) != 0 {
        report_file = seam_call(seam, 0x00c0_1ef0, obj, &[file_id, marker_a_id]);
        if report_file == 0 {
            report_file = seam_call(seam, 0x00c0_1ef0, obj, &[file_id, marker_b_id]);
        }
        if report_file != 0 {
            seam_call(seam, 0x00c0_07fc, obj, &[file_buf_id, 0x104, sdk_path_id]);
            seam_call(seam, 0x00c0_0fcc, obj, &[file_buf_id, 0x104, report_file]);
            report_file = file_buf_id;
        } else if file_starts_dotdot {
            seam_call(seam, 0x00c0_07fc, obj, &[file_buf_id, 0x104, sdk_path_id]);
            seam_call(seam, 0x00c0_0fcc, obj, &[file_buf_id, 0x104, marker_c_id]);
            seam_call(seam, 0x00c0_0fcc, obj, &[file_buf_id, 0x104, file_tail_id]);
            report_file = file_buf_id;
        }
    }
    if report_file == 0 {
        report_file = file_id;
        line_no = line;
    }
    let result = vdispatch(seam, log, 0x0c, &[report_file, line_no, msg_buf_id]);
    if result == 5 {
        vdispatch(seam, obj, 0x10, &[sound_id, 0]);
    }
}

/// 0x00570d50 - codex pair check: resolve both input pointers (words
/// at input +0x28 and +0x20) through the free call 0x0056fbf0; when
/// both resolve and the second's virtual at byte offset 0x100 answers
/// true, register through the owner (this -8, caller binds it) call
/// 0x00568540 with (input word at +0x28, second) and answer true.
pub fn sys_570d50(
    seam: Seam,
    obj: &mut Obj,
    owner: &mut Obj,
    input: &Obj,
    second: &mut Obj,
) -> bool {
    let mut result = false;
    let a = seam_call(seam, 0x0056_fbf0, obj, &[input.word(0x28) as i64]);
    let b = seam_call(seam, 0x0056_fbf0, obj, &[input.word(0x20) as i64]);
    if a != 0 && b != 0 && vdispatch(seam, second, 0x100, &[]) != 0 {
        seam_call(seam, 0x0056_8540, owner, &[input.word(0x28) as i64, b]);
        result = true;
    }
    result
}

/// 0x00570df0 - notify the node chain: the first node is at this
/// +0x14; each node is notified through its virtual at byte offset
/// 0x00 with this, then the walk follows the link word at node +0x14
/// (the next node starts 16 bytes before its link; caller binds the
/// chain in list order) and stops when the link word is null.
pub fn sys_570df0(seam: Seam, obj: &mut Obj, nodes: &mut [Obj], this_id: i64) {
    for node in nodes.iter_mut() {
        vdispatch(seam, node, 0x00, &[this_id]);
        if node.word(0x14) == 0 {
            break;
        }
    }
    let _ = obj;
}
