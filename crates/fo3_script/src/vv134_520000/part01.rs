//! Part 01: the two RA-139 rows. Both are script-command handlers that
//! extract (quest form, objective index, state flag), look the objective
//! entry up on the quest, and rewrite the entry's state, with a script
//! error report when the objective (or the quest) does not exist.

// ---------------------------------------------------------------------------
// Shared model.
//
// QuestForm: the quest form both handlers operate on.
//   flags     — byte at offset 0x3c; both handlers gate on (flags & 2).
//   id        — unsigned form id at offset 0x0c.
//   editor_id — string returned by the virtual call at vtable slot 78
//               (offset 0x138), used as the %s argument of both reports.
// QuestObjective: one objective entry of the quest.
//   state         — signed int at offset 0x20.
//   set_state_log — every value handed to the entry's state setter, in
//                   call order (the setter itself is connected at the
//                   integration stage; the log is the seam).
// ---------------------------------------------------------------------------

pub struct QuestForm {
    pub flags: u8,
    pub id: u32,
    pub editor_id: String,
}

pub struct QuestObjective {
    pub state: i32,
    pub set_state_log: Vec<i32>,
}

/// Format string for a missing objective (verified byte-for-byte,
/// including the terminating NUL, in the binary .rdata).
pub const OBJECTIVE_MISSING_FORMAT: &str =
    "Script error: objective %d does not exist in quest %s (%08X)";
/// Format string for a missing quest (verified byte-for-byte,
/// including the terminating NUL, in the binary .rdata).
pub const QUEST_MISSING_FORMAT: &str = "Script error: quest %s (%08X) does not exist.";

/// One error-report call, with its arguments in canon order.
pub enum ScriptErrorReport {
    ObjectiveMissing {
        index: i32,
        quest_name: String,
        quest_id: u32,
    },
    QuestMissing {
        quest_name: String,
        quest_id: u32,
    },
}

impl ScriptErrorReport {
    pub fn format(&self) -> &'static str {
        match self {
            ScriptErrorReport::ObjectiveMissing { .. } => OBJECTIVE_MISSING_FORMAT,
            ScriptErrorReport::QuestMissing { .. } => QUEST_MISSING_FORMAT,
        }
    }
}

// ---------------------------------------------------------------------------
// 0x0052db10: set objective completed.
// Extraction failure -> false. With a form: look the entry up by stage;
// when found and the form's (flags & 2) gate is clear, an enabled flag
// converts a state <= 1 into ((unsigned char)state & 1) | 2, and a
// cleared flag sets state 0. A missing entry reports the objective
// error (index, name, id — the binary evaluates id first, then the
// name call). A null form is the RA-139 special case: the canon else
// branch passes the null form's own name/id to the quest error report
// and crashes reading the id before any print; here it is replaced by
// the same report with placeholder name/id. Always true otherwise.
// ---------------------------------------------------------------------------

pub fn set_objective_completed(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut i32, &mut i32) -> bool,
    forms: &[QuestForm],
    entries: &mut [QuestObjective],
    find_entry: &mut dyn FnMut(usize, i32) -> Option<usize>,
    report_error: &mut dyn FnMut(ScriptErrorReport),
) -> bool {
    let mut form: Option<usize> = None;
    let mut stage: i32 = 0;
    let mut enabled: i32 = 0;
    if !extract(&mut form, &mut stage, &mut enabled) {
        return false;
    }
    match form {
        Some(quest) => match find_entry(quest, stage) {
            Some(entry) => {
                if forms[quest].flags & 2 == 0 {
                    if enabled != 0 {
                        if entries[entry].state <= 1 {
                            let converted = ((entries[entry].state as u8 & 1) | 2) as i32;
                            entries[entry].set_state_log.push(converted);
                        }
                    } else {
                        entries[entry].set_state_log.push(0);
                    }
                }
            }
            None => {
                let id = forms[quest].id;
                let name = forms[quest].editor_id.clone();
                report_error(ScriptErrorReport::ObjectiveMissing {
                    index: stage,
                    quest_name: name,
                    quest_id: id,
                });
            }
        },
        None => {
            // RA-139 replacement for the canon crash branch: the canon
            // reads the null form's id (absolute address 0x0c) and calls
            // its name getter on a null this, so the report is never
            // reached. Emit the intended "does not exist" report with
            // placeholder name/id instead.
            report_error(ScriptErrorReport::QuestMissing {
                quest_name: String::new(),
                quest_id: 0,
            });
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x0052dc00: set objective displayed.
// Extraction failure -> false. With a quest: look the objective up by
// index; when found and the quest's (flags & 2) gate is clear, a
// nonzero state sets 1 unless the objective's state bit 0 is already
// set, and a zero state sets 0. A missing objective reports the
// objective error (index, editor id, id — the binary evaluates id
// first, then the editor-id call). A null quest is the RA-139 special
// case, replaced exactly as in set_objective_completed above.
// Always true otherwise.
// ---------------------------------------------------------------------------

pub fn set_objective_displayed(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut u32, &mut u32) -> bool,
    forms: &[QuestForm],
    entries: &mut [QuestObjective],
    find_objective: &mut dyn FnMut(usize, u32) -> Option<usize>,
    report_error: &mut dyn FnMut(ScriptErrorReport),
) -> bool {
    let mut quest_out: Option<usize> = None;
    let mut objective_index: u32 = 0;
    let mut state: u32 = 0;
    if !extract(&mut quest_out, &mut objective_index, &mut state) {
        return false;
    }
    match quest_out {
        Some(quest) => match find_objective(quest, objective_index) {
            Some(objective) => {
                if forms[quest].flags & 2 == 0 {
                    if state != 0 {
                        if entries[objective].state & 1 == 0 {
                            entries[objective].set_state_log.push(1);
                        }
                    } else {
                        entries[objective].set_state_log.push(0);
                    }
                }
            }
            None => {
                let id = forms[quest].id;
                let name = forms[quest].editor_id.clone();
                report_error(ScriptErrorReport::ObjectiveMissing {
                    index: objective_index as i32,
                    quest_name: name,
                    quest_id: id,
                });
            }
        },
        None => {
            // RA-139 replacement for the canon crash branch (same
            // shape as set_objective_completed): placeholder report.
            report_error(ScriptErrorReport::QuestMissing {
                quest_name: String::new(),
                quest_id: 0,
            });
        }
    }
    true
}
