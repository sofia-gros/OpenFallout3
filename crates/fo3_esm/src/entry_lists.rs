//! Entry-list helpers: a save walk over a form-entry list, the
//! priority-ordered timed-entry list with its linked companion
//! list (add, add-and-link, clear and load), a draining clear
//! with a tail sub-object clear, and the remove-by-value list
//! operation.
//!
//! The original lists are intrusive singly linked lists whose
//! head node is embedded in the owner. The port keeps each list
//! as the sequence of its node items: the helpers' verified net
//! effects (insert-before shifts the target item right, a null
//! head item is filled in place, head removal takes the following
//! node's contents) are exactly sequence insert / remove
//! operations, and allocation of nodes and entries is not
//! modelled.

/// One entry of the save list: the form identifier stored at the
/// entry's start, its two words, and the float held by its
/// optional sub-object (at the sub-object's own offset 8).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SaveListEntry {
    /// The form identifier written first.
    pub form_id: u32,
    /// The word at offset 4 (written second of the two words).
    pub word_04: u16,
    /// The word at offset 6 (written first of the two words).
    pub word_06: u16,
    /// The sub-object's float, when a sub-object is present.
    pub sub_value: Option<f32>,
}

/// The save buffer as the entry-list save sees it: a saving flag,
/// a header open / finalize pair, and the form and byte write
/// entry points.
pub trait EntrySaveBuffer {
    /// Whether the buffer's saving flag is set.
    fn is_saving(&self) -> bool;
    /// Open the list header; the returned token is handed back
    /// to the finalize call.
    fn open_header(&mut self) -> u32;
    /// Write one form reference.
    fn write_form(&mut self, form_id: u32);
    /// Write one word (2 bytes).
    fn write_word(&mut self, value: u16);
    /// Write one float (4 bytes).
    fn write_float(&mut self, value: f32);
    /// Finalize the header with the number of entries written.
    fn close_header(&mut self, count: u32, header: u32);
}

/// An owner's form-entry list, embedded at the owner's +0x14.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FormEntrySaveList {
    /// The entries in list order.
    pub entries: Vec<SaveListEntry>,
}

impl FormEntrySaveList {
    /// Save the list into the buffer: when the buffer is not in
    /// saving mode nothing happens at all. Otherwise the header
    /// is opened first, each entry writes its form, its word at
    /// offset 6, its word at offset 4, and a float — the
    /// sub-object's float, or -1.0 when the entry has no
    /// sub-object — and the header is finalized with the number
    /// of entries written.
    pub fn save_entries(&self, buffer: &mut dyn EntrySaveBuffer) {
        if !buffer.is_saving() {
            return;
        }
        let header = buffer.open_header();
        let mut count: u32 = 0;
        for entry in &self.entries {
            buffer.write_form(entry.form_id);
            buffer.write_word(entry.word_06);
            buffer.write_word(entry.word_04);
            buffer.write_float(entry.sub_value.unwrap_or(-1.0));
            count += 1;
        }
        buffer.close_header(count, header);
    }
}

/// One timed entry: the object it acts on, its count and
/// priority words, an attached data value (a timer token in the
/// load row), and a port-side identity token standing in for the
/// entry's address, which the original uses to find the entry
/// again in the companion list operations.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TimedEntry {
    /// The identity token (the entry's address in the original).
    pub token: u32,
    /// The object stored at offset 0.
    pub object: u32,
    /// The count word at offset 4.
    pub count: u16,
    /// The priority word at offset 6.
    pub priority: u16,
    /// The data value at offset 8.
    pub data: i32,
}

/// A notify target for the add-and-link rows: its one used entry
/// point receives a flags value.
pub trait TimedEntryTarget {
    /// Notify the target with the given flags.
    fn notify(&mut self, flags: u32);
}

/// The stream the timed-entry load reads from: its flag bit, a
/// count read, a form-ID read, word and float reads, and the
/// notify entry point of the target it supplies.
pub trait TimedEntryStream {
    /// Whether the stream's flag bit is set.
    fn is_flagged(&self) -> bool;
    /// Read the stored entry count.
    fn read_entry_count(&mut self) -> u32;
    /// Read one form identifier.
    fn read_form_id(&mut self) -> u32;
    /// Read one word (2 bytes).
    fn read_word(&mut self) -> u16;
    /// Read one float (4 bytes).
    fn read_float(&mut self) -> f32;
    /// Notify the stream's target with the given flags.
    fn notify_target(&mut self, flags: u32);
}

/// An owner holding two entry lists: the priority-ordered list
/// (head embedded at +4) and the linked list (head embedded at
/// +0x14) that mirrors added entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimedEntryOwner {
    /// The priority-ordered entries, in list order.
    pub priority_entries: Vec<TimedEntry>,
    /// The linked entries, in list order.
    pub linked_entries: Vec<TimedEntry>,
    next_token: u32,
}

impl TimedEntryOwner {
    /// An owner with both lists empty.
    pub fn new() -> Self {
        TimedEntryOwner {
            priority_entries: Vec::new(),
            linked_entries: Vec::new(),
            next_token: 1,
        }
    }

    /// Add an entry to the priority list: the walk passes item
    /// nodes in order and stops at the first entry whose priority
    /// is greater than the new one; the new entry is inserted
    /// before that entry, or after the last entry whose priority
    /// is not greater, or at the head position of an empty list.
    /// The created entry is returned.
    pub fn add_entry(&mut self, priority: u16, count: u16, object: u32, data: i32) -> TimedEntry {
        let entry = TimedEntry {
            token: self.next_token,
            object,
            count,
            priority,
            data,
        };
        self.next_token += 1;
        let position = self
            .priority_entries
            .iter()
            .position(|existing| existing.priority > priority)
            .unwrap_or(self.priority_entries.len());
        self.priority_entries.insert(position, entry);
        entry
    }

    /// Add an entry and link it: the entry is created through the
    /// priority add, pushed onto the head of the linked list, and
    /// the target is notified with the flag value 0x80000000.
    pub fn add_entry_and_link(
        &mut self,
        target: &mut dyn TimedEntryTarget,
        priority: u16,
        count: u16,
        object: u32,
        data: i32,
    ) {
        let entry = self.add_entry(priority, count, object, data);
        self.linked_entries.insert(0, entry);
        target.notify(0x8000_0000);
    }

    /// Clear the linked list: entries are drained in list order
    /// and each drained entry is also removed from the priority
    /// list (matched by its identity token).
    pub fn clear_linked_entries(&mut self) {
        let drained: Vec<TimedEntry> = self.linked_entries.drain(..).collect();
        for entry in drained {
            if let Some(position) = self
                .priority_entries
                .iter()
                .position(|existing| existing.token == entry.token)
            {
                self.priority_entries.remove(position);
            }
        }
    }

    /// Load entries from the stream: when the stream's flag bit
    /// is clear nothing happens. A non-empty linked list is
    /// cleared first. Then, for each of the stream's stored
    /// entries: a form ID is read and looked up, the priority
    /// word, count word and duration float are read, and a
    /// missing object skips the rest of the entry. A duration
    /// other than -1.0 creates a timer through the seam (the
    /// timer token becomes the entry's data; -1.0 leaves it 0).
    /// Each created entry is added to the priority list, pushed
    /// onto the linked list, and announced to the stream's
    /// target with the flag value 0x80000000.
    pub fn load_entries(
        &mut self,
        stream: &mut dyn TimedEntryStream,
        lookup: impl Fn(u32) -> Option<u32>,
        create_timer: impl Fn(f32) -> i32,
    ) {
        if !stream.is_flagged() {
            return;
        }
        if !self.linked_entries.is_empty() {
            self.clear_linked_entries();
        }
        let total = stream.read_entry_count();
        for _ in 0..total {
            let form_id = stream.read_form_id();
            let object = lookup(form_id);
            let priority = stream.read_word();
            let count = stream.read_word();
            let duration = stream.read_float();
            let Some(object) = object else {
                continue;
            };
            let timer = if duration != -1.0 { create_timer(duration) } else { 0 };
            let entry = self.add_entry(priority, count, object, timer);
            self.linked_entries.insert(0, entry);
            stream.notify_target(0x8000_0000);
        }
    }
}

/// An owner's plain entry list (head embedded at +4) whose items
/// are released one by one by the draining clear, which finishes
/// with the clear of a tail sub-object.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrainingEntryList {
    /// The item tokens, in list order.
    pub items: Vec<u32>,
}

impl DrainingEntryList {
    /// Drain the list: every item is taken in list order (the
    /// releases themselves are not modelled), leaving the list
    /// empty, and the tail sub-object's clear runs last.
    pub fn drain_with_tail_clear(&mut self, clear_tail: impl FnOnce()) {
        self.items.clear();
        clear_tail();
    }
}

/// Remove the first list entry equal to the given value: a zero
/// value is a no-op, and a value that is not in the list changes
/// nothing.
pub fn remove_list_entry(entries: &mut Vec<u32>, value: u32) {
    if value == 0 {
        return;
    }
    if let Some(position) = entries.iter().position(|entry| *entry == value) {
        entries.remove(position);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Default)]
    struct RecordingBuffer {
        saving: bool,
        events: RefCell<Vec<String>>,
    }

    impl EntrySaveBuffer for RecordingBuffer {
        fn is_saving(&self) -> bool {
            self.saving
        }
        fn open_header(&mut self) -> u32 {
            self.events.borrow_mut().push("open".to_string());
            77
        }
        fn write_form(&mut self, form_id: u32) {
            self.events.borrow_mut().push(format!("form {form_id}"));
        }
        fn write_word(&mut self, value: u16) {
            self.events.borrow_mut().push(format!("word {value}"));
        }
        fn write_float(&mut self, value: f32) {
            self.events.borrow_mut().push(format!("float {value}"));
        }
        fn close_header(&mut self, count: u32, header: u32) {
            self.events
                .borrow_mut()
                .push(format!("close {count} {header}"));
        }
    }

    #[test]
    fn save_entries_writes_in_order_with_default_float() {
        let list = FormEntrySaveList {
            entries: vec![
                SaveListEntry {
                    form_id: 10,
                    word_04: 4,
                    word_06: 6,
                    sub_value: Some(2.5),
                },
                SaveListEntry {
                    form_id: 20,
                    word_04: 1,
                    word_06: 2,
                    sub_value: None,
                },
            ],
        };
        let mut buffer = RecordingBuffer {
            saving: true,
            events: RefCell::new(Vec::new()),
        };
        list.save_entries(&mut buffer);
        assert_eq!(
            buffer.events.borrow().as_slice(),
            [
                "open",
                "form 10",
                "word 6",
                "word 4",
                "float 2.5",
                "form 20",
                "word 2",
                "word 1",
                "float -1",
                "close 2 77",
            ]
        );
    }

    #[test]
    fn save_entries_does_nothing_when_not_saving() {
        let list = FormEntrySaveList {
            entries: vec![SaveListEntry::default()],
        };
        let mut buffer = RecordingBuffer {
            saving: false,
            events: RefCell::new(Vec::new()),
        };
        list.save_entries(&mut buffer);
        assert!(buffer.events.borrow().is_empty());
    }

    #[test]
    fn add_entry_inserts_in_priority_order() {
        let mut owner = TimedEntryOwner::new();
        owner.add_entry(5, 1, 100, 0);
        owner.add_entry(3, 1, 101, 0);
        owner.add_entry(5, 1, 102, 0);
        owner.add_entry(9, 1, 103, 0);
        let order: Vec<u32> = owner.priority_entries.iter().map(|e| e.object).collect();
        assert_eq!(order, [101, 100, 102, 103]);
        let first = owner.priority_entries[0];
        assert_eq!(first.priority, 3);
        assert_eq!(first.count, 1);
    }

    #[test]
    fn add_entry_and_link_pushes_head_and_notifies() {
        struct Target {
            flags: Vec<u32>,
        }
        impl TimedEntryTarget for Target {
            fn notify(&mut self, flags: u32) {
                self.flags.push(flags);
            }
        }
        let mut owner = TimedEntryOwner::new();
        let mut target = Target { flags: Vec::new() };
        owner.add_entry_and_link(&mut target, 1, 2, 50, 7);
        owner.add_entry_and_link(&mut target, 1, 2, 51, 8);
        let linked: Vec<u32> = owner.linked_entries.iter().map(|e| e.object).collect();
        assert_eq!(linked, [51, 50]);
        assert_eq!(target.flags, [0x8000_0000, 0x8000_0000]);
        assert_eq!(owner.linked_entries[0].data, 8);
    }

    #[test]
    fn clear_linked_entries_removes_matching_priority_entries() {
        let mut owner = TimedEntryOwner::new();
        let kept = owner.add_entry(1, 1, 60, 0);
        let linked = owner.add_entry(2, 1, 61, 0);
        owner.add_entry(3, 1, 62, 0);
        owner.linked_entries.push(linked);
        owner.clear_linked_entries();
        assert!(owner.linked_entries.is_empty());
        let remaining: Vec<u32> = owner.priority_entries.iter().map(|e| e.object).collect();
        assert_eq!(remaining, [60, 62]);
        assert_eq!(owner.priority_entries[0], kept);
    }

    struct ScriptStream {
        flagged: bool,
        total: u32,
        ids: Vec<u32>,
        words: Vec<u16>,
        floats: Vec<f32>,
        notified: Vec<u32>,
    }

    impl TimedEntryStream for ScriptStream {
        fn is_flagged(&self) -> bool {
            self.flagged
        }
        fn read_entry_count(&mut self) -> u32 {
            self.total
        }
        fn read_form_id(&mut self) -> u32 {
            self.ids.remove(0)
        }
        fn read_word(&mut self) -> u16 {
            self.words.remove(0)
        }
        fn read_float(&mut self) -> f32 {
            self.floats.remove(0)
        }
        fn notify_target(&mut self, flags: u32) {
            self.notified.push(flags);
        }
    }

    #[test]
    fn load_entries_builds_entries_and_timers() {
        let mut owner = TimedEntryOwner::new();
        let stale = owner.add_entry(1, 1, 99, 0);
        owner.linked_entries.push(stale);
        let mut stream = ScriptStream {
            flagged: true,
            total: 3,
            ids: vec![1000, 2000, 3000],
            words: vec![7, 1, 8, 2, 9, 3],
            floats: vec![-1.0, 4.5, 1.0],
            notified: Vec::new(),
        };
        let timers = RefCell::new(Vec::new());
        owner.load_entries(
            &mut stream,
            |id| if id == 2000 { None } else { Some(id + 1) },
            |duration| {
                timers.borrow_mut().push(duration);
                555
            },
        );
        // The stale linked entry was cleared first, taking its
        // priority entry with it; the missing object was skipped.
        let objects: Vec<u32> = owner.priority_entries.iter().map(|e| e.object).collect();
        assert_eq!(objects, [1001, 3001]);
        assert_eq!(owner.priority_entries[0].data, 0);
        assert_eq!(owner.priority_entries[1].data, 555);
        assert_eq!(timers.borrow().as_slice(), [1.0]);
        assert_eq!(stream.notified, [0x8000_0000, 0x8000_0000]);
        let linked: Vec<u32> = owner.linked_entries.iter().map(|e| e.object).collect();
        assert_eq!(linked, [3001, 1001]);
    }

    #[test]
    fn load_entries_does_nothing_when_stream_not_flagged() {
        let mut owner = TimedEntryOwner::new();
        let mut stream = ScriptStream {
            flagged: false,
            total: 1,
            ids: vec![1],
            words: vec![1, 1],
            floats: vec![1.0],
            notified: Vec::new(),
        };
        owner.load_entries(&mut stream, |id| Some(id), |_| 1);
        assert!(owner.priority_entries.is_empty());
        assert_eq!(stream.ids, [1]);
    }

    #[test]
    fn drain_with_tail_clear_empties_then_clears_tail() {
        let mut list = DrainingEntryList { items: vec![3, 1, 4] };
        let order = RefCell::new(Vec::new());
        list.drain_with_tail_clear(|| order.borrow_mut().push("tail"));
        assert!(list.items.is_empty());
        assert_eq!(order.borrow().as_slice(), ["tail"]);
    }

    #[test]
    fn remove_list_entry_removes_first_match_only() {
        let mut entries = vec![5, 7, 5, 9];
        remove_list_entry(&mut entries, 5);
        assert_eq!(entries, [7, 5, 9]);
        remove_list_entry(&mut entries, 0);
        assert_eq!(entries, [7, 5, 9]);
        remove_list_entry(&mut entries, 42);
        assert_eq!(entries, [7, 5, 9]);
    }
}
