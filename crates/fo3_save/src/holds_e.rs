//! 006d85d0: format a change-flag summary string for one form.
use crate::Rec;

pub trait SeamE {
    fn adjust_flags(&mut self, rec: &mut Rec, flags: u32) -> u32;
    fn save_size(&mut self, rec: &mut Rec, form: bool, flag: u32) -> i32;
    fn alt_size(&mut self, rec: &mut Rec, form: bool, flag: u32) -> i32;
    /// Returns (refr present, refr base-object form type if any).
    fn cast_refr(&mut self, rec: &mut Rec, form: bool) -> (bool, Option<u8>);
    /// Returns mobile present? -> process present? -> process level.
    fn cast_mobile(&mut self, rec: &mut Rec, form: bool) -> Option<Option<i32>>;
    /// None = cast to quest failed; Some(has_script).
    fn quest_has_script(&mut self, rec: &mut Rec, form: bool) -> Option<bool>;
}

fn pad(text: &str) -> String {
    let mut t = text.to_string();
    while t.len() < 25 { t.push(' '); }
    t.push(' ');
    t
}

// 0x006d85d0
pub fn format_change_summary<S: SeamE>(s: &mut S, rec: &mut Rec, form: bool, flags_in: u32, ty: u8, details: bool) -> String {
    let mut buffer = String::new();
    let mut flags = flags_in;
    if form { flags = s.adjust_flags(rec, flags); }
    let base: i32 = if !details && form { s.save_size(rec, true, 0) } else { 0 };
    let (refr, refr_base_ty) = s.cast_refr(rec, form);
    let mobile = s.cast_mobile(rec, form);
    let mut text = String::new(); // canon local buffer; stale-text branches reuse it
    if let Some(proc_level) = mobile {
        let level = proc_level.unwrap_or(-1);
        let name = match level { -1 => Some("None"), 3 => Some("Low"), 2 => Some("Mid Low"), 1 => Some("Middle High"), 0 => Some("High"), _ => None };
        if let Some(n) = name {
            if details {
                text = format!("Process Level: {}", match level { -1 => "None", 3 => "Low", 2 => "Middle Low", 1 => "Middle High", _ => "High" });
                buffer.push_str(&text); buffer.push_str("\r\n");
            } else {
                text = format!("{}({})", n, base);
                buffer.push_str(&pad(&text));
            }
        }
        // unknown level: canon appends uninitialised text (UB) — not reproduced
    } else if base != 0 && !details {
        text = format!("Base({})", base);
        buffer.push_str(&pad(&text));
    }
    macro_rules! entry {
        ($flag:expr, $name:expr, $label:expr) => {
            if flags & $flag != 0 {
                if details { buffer.push_str(concat!($name, "\r\n")); }
                else { text = format!("{}({})", $label, s.save_size(rec, form, $flag) - base); buffer.push_str(&pad(&text)); }
            }
        };
    }
    macro_rules! stale {
        ($flag:expr, $name:expr) => {
            if flags & $flag != 0 {
                if details { buffer.push_str(concat!($name, "\r\n")); }
                else { buffer.push_str(&pad(&text)); }
            }
        };
    }
    entry!(0x1, "CHANGE_FORM_FLAGS", "Form Flags");
    if ty == 42 || ty == 43 {
        entry!(0x2, "CHANGE_ACTOR_BASE_DATA", "Base Data");
        entry!(0x10, "CHANGE_ACTOR_BASE_SPELLLIST", "Spell List");
        entry!(0x20, "CHANGE_ACTOR_BASE_FULLNAME", "Full Name");
        if ty == 42 { entry!(0x200, "CHANGE_NPC_SKILLS", "Skills"); }
        else { entry!(0x200, "CHANGE_CREATURE_SKILLS", "Skills"); }
    } else if ty == 71 {
        entry!(0x2, "CHANGE_QUEST_FLAGS", "Quest Flags");
        stale!(0x8000_0000, "CHANGE_QUEST_STAGES");
        if flags & 0x4000_0000 != 0 {
            if details { buffer.push_str("CHANGE_QUEST_SCRIPT\r\n"); }
            else {
                match s.quest_has_script(rec, form) {
                    Some(false) => { if form { text = "Quest Script(No longer has script locals)".to_string(); } }
                    _ => { text = format!("Quest Script({})", s.save_size(rec, form, 0x4000_0000) - base); }
                }
                buffer.push_str(&pad(&text));
            }
        }
    } else if ty == 70 {
        stale!(0x8000_0000, "CHANGE_TOPIC_SAIDONCE");
    } else if ty == 73 {
        entry!(0x8000_0000, "CHANGE_PACKAGE_NEVER_RUN", "Never Run Flag");
        entry!(0x4000_0000, "CHANGE_PACKAGE_WAITING", "Waiting Flag");
    } else if ty == 57 {
        entry!(0x2, "CHANGE_CELL_FLAGS", "Cell Flags");
        entry!(0x8000_0000, "CHANGE_CELL_SEENDATA", "Seen Data");
        entry!(0x4000_0000, "CHANGE_CELL_DETACHTIME", "Detach Time");
        entry!(0x8, "CHANGE_CELL_OWNERSHIP", "Ownership");
        entry!(0x4, "CHANGE_CELL_FULLNAME", "Full Name");
    } else if ty == 8 {
        entry!(0x2, "CHANGE_FACTION_FLAGS", "Faction Flags");
        entry!(0x4, "CHANGE_FACTION_REACTIONS", "Faction Reactions");
    } else if ty == 25 {
        entry!(0x20, "CHANGE_BOOK_TEACHES_SKILL", "Book Skill");
    } else if (58..=64).contains(&ty) {
        if flags & 0x2 != 0 {
            if details { buffer.push_str("CHANGE_REFR_MOVE\r\n"); }
            else { let v = if form { s.alt_size(rec, true, 0x2) } else { 0 }; text = format!("Moved({})", v); buffer.push_str(&pad(&text)); }
        }
        if flags & 0x4 != 0 {
            if details { buffer.push_str("CHANGE_REFR_HAVOK_MOVE\r\n"); }
            else {
                let v = if flags & 2 != 0 { s.save_size(rec, form, 0x4) - base }
                    else if form { s.alt_size(rec, true, 4) + s.save_size(rec, true, 4) - base } else { 0 };
                text = format!("Havok Moved({})", v); buffer.push_str(&pad(&text));
            }
        }
        entry!(0x1000_0000, "CHANGE_REFR_ANIMATION", "Animation");
        entry!(0x10, "CHANGE_REFR_SCALE", "Scale");
        entry!(0x20, "CHANGE_REFR_INVENTORY", "Inventory");
        if ty == 59 || ty == 60 {
            entry!(0x20_0000, "CHANGE_ACTOR_DAMAGE_MODIFIERS", "Damage Modifiers");
            entry!(0x80_0000, "CHANGE_ACTOR_PERMANENT_MODIFIERS", "Script Modifiers");
            entry!(0x10_0000, "CHANGE_ACTOR_TEMP_MODIFIERS", "Temp Modifiers");
            entry!(0x8_0000, "CHANGE_ACTOR_DISPOSITION_MODIFIERS", "Disp Modifiers");
            if flags & 0x400 != 0 {
                if details { buffer.push_str("CHANGE_ACTOR_LIFESTATE\r\n"); }
                else {
                    let old = if form { s.save_size(rec, true, flags & 4) } else { 0 };
                    let v = if form { s.save_size(rec, true, (flags & 4) + 1024) - old } else { 0 };
                    text = format!("Life State({})", v); buffer.push_str(&pad(&text));
                }
            }
            // type 59: canon has an empty block here (no-op)
        } else {
            entry!(0x1000, "CHANGE_OBJECT_EXTRA_LOCK", "Lock");
            entry!(0x20_0000, "CHANGE_OBJECT_EMPTY", "Empty Flag");
            if !refr || refr_base_ty == Some(28) {
                entry!(0x2_0000, "CHANGE_DOOR_EXTRA_TELEPORT", "Teleport");
            }
            entry!(0x80_0000, "CHANGE_OPEN_STATE", "Open State");
            entry!(0x40_0000, "CHANGE_OPEN_DEFAULT_STATE", "Default Open State");
        }
    }
    buffer
}
