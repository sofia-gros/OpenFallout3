//! Spell lists: the paired spell / leveled-spell lists of an
//! actor or form component — reporting, sizing, saving,
//! loading, adding, comparing, resolving, and copying.
//!
//! Collaborators (the field writer, the save and load
//! streams, the form lookup and casts, the player character,
//! the diagnostics reports) appear as supplied traits or
//! closures, as in the other w01 modules: each carries
//! exactly the result the original branches on, the call is
//! declared and made, not re-implemented. The diagnostics
//! reports are seams carrying the report arguments; the
//! report bodies themselves are a separate, undecided
//! family and are not implemented here.

/// One spell item as the list rows see it: its identity
/// token, its form id, and its flags dword at +0x08.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellItem {
    /// The item identity token.
    pub token: usize,
    /// The item's form id.
    pub form_id: u32,
    /// The flags dword at +0x08.
    pub flags: u32,
}

impl SpellItem {
    /// An item carrying only its identity token (the fields
    /// the receiving row does not read stay zero).
    pub fn from_token(token: usize) -> Self {
        SpellItem {
            token,
            form_id: 0,
            flags: 0,
        }
    }
}

/// One spell list, kept as the sequence of its nodes; a
/// node's item may be empty. The head node of the original
/// is the first element.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpellList {
    /// The nodes, in list order.
    pub nodes: Vec<Option<SpellItem>>,
}

impl SpellList {
    /// Clear the list (the list-clear call of the load
    /// rows).
    pub fn clear(&mut self) {
        self.nodes.clear();
    }

    /// Add an item at the head of the list.
    pub fn add_head(&mut self, item: SpellItem) {
        self.nodes.insert(0, Some(item));
    }

    /// Add an item to the list (the append call of the add
    /// rows).
    pub fn add(&mut self, item: SpellItem) {
        self.nodes.push(Some(item));
    }

    /// Whether any node's item is the given token.
    pub fn contains(&self, token: usize) -> bool {
        self.nodes
            .iter()
            .any(|node| matches!(node, Some(item) if item.token == token))
    }

    /// The number of nodes holding an item.
    pub fn item_count(&self) -> usize {
        self.nodes.iter().filter(|node| node.is_some()).count()
    }
}

/// The paired lists: the spell list and the leveled-spell
/// list of one owner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpellLists {
    /// The spell list.
    pub spells: SpellList,
    /// The leveled-spell list.
    pub leveled: SpellList,
}

impl SpellLists {
    /// Report every unflagged spell: both lists are walked
    /// from their head node, stopping at the first node
    /// without an item; each item whose flags bit 5 is clear
    /// is reported under the SPLO tag with its form id,
    /// through the field-report seam.
    pub fn report_unflagged(&self, report: &mut dyn FnMut(u32, u32)) {
        for list in [&self.spells, &self.leveled] {
            for node in &list.nodes {
                let Some(item) = node else { break };
                if (item.flags >> 5) & 1 == 0 {
                    report(0x4f4c_5053, item.form_id);
                }
            }
        }
    }

    /// The saved size of the lists, as a word: zero unless
    /// the flags carry 0x10. Then the base is six when the
    /// stream writes block headers, plus two, plus four per
    /// item in each list. With the debug log enabled and the
    /// stream info present, the size is logged against the
    /// info's form. The result is the base truncated to a
    /// short.
    pub fn saved_size(&self, flags: u8, env: &mut SpellSizeEnv<'_>) -> i16 {
        let mut base: i32 = 0;
        if flags & 0x10 != 0 {
            if env.header_mode {
                base = 6;
            }
            base += 2;
            let count1 = self.spells.item_count() as i32;
            let index = base + count1 * 4;
            let count2 = self.leveled.item_count() as i32;
            let result = index + count2 * 4;
            if env.debug_enabled {
                if let Some(info) = env.stream_info {
                    let editor_id = (env.editor_id)(info.form_id);
                    (env.debug_log)(&SpellSizeLog {
                        size: result as u16,
                        form_id: info.form_id,
                        editor_id,
                        flags: info.flags,
                        line: 0x51b,
                    });
                }
            }
            base = result;
        }
        base as i16
    }

    /// Save both lists to the save stream: nothing is
    /// written unless the flags carry 0x10. In block mode a
    /// BLOK tag and header word open the block; the count
    /// word follows (backpatched after the walk), then each
    /// list's item form ids in order, through the stream's
    /// form-id writer. With the debug log enabled and a
    /// debug form present, the written size is logged. In
    /// block mode the header word is backpatched with the
    /// block length.
    pub fn save<S: SpellSaveStream>(&self, flags: u32, stream: &mut S) {
        if flags & 0x10 != 0 {
            let header_size: u16 = 0;
            let mut patch: u32 = 0;
            let start = stream.position();
            let start = if stream.debug_enabled() {
                stream.position()
            } else {
                start
            };
            if stream.block_mode() {
                let tag: u32 = 0x424c_4f4b;
                stream.write(&tag.to_le_bytes());
                patch = stream.position();
                stream.write(&header_size.to_le_bytes());
            }
            let mut count: u32 = 0;
            let count_patch = stream.position();
            stream.write(&count.to_le_bytes()[..2]);
            for list in [&self.spells, &self.leveled] {
                for node in &list.nodes {
                    if let Some(item) = node {
                        stream.write_form_id(item.form_id);
                        count += 1;
                    }
                }
            }
            stream.write_word_at(count_patch, count as u16);
            if stream.debug_enabled() {
                if let Some(info) = stream.debug_info() {
                    let end = stream.position();
                    let name = stream.form_debug_name(info.form_id);
                    stream.debug_log(&SpellSaveLog {
                        size: end.wrapping_sub(start),
                        form_id: info.form_id,
                        name,
                        flags: info.flags,
                        line: 0x54f,
                    });
                }
            }
            if stream.block_mode() {
                let end = stream.position();
                stream.write_word_at(patch, end.wrapping_sub(patch) as u16);
            }
        }
    }

    /// Write both lists through a bookmark stream: nothing
    /// runs unless bit 4 of the stream's flags word (read at
    /// the stream's +0x17) is set. Each list's item tokens
    /// are written as references under a count bookmark, the
    /// first list, then the second.
    pub fn write_lists<S: BookmarkListStream>(&self, stream: &mut S) {
        let flags = stream.flags_word();
        if (flags >> 4) & 1 != 0 {
            for list in [&self.spells, &self.leveled] {
                let mut count: u32 = 0;
                let bookmark = stream.bookmark();
                for node in &list.nodes {
                    if let Some(item) = node {
                        stream.write_reference(item.token);
                        count += 1;
                    }
                }
                stream.backpatch(count, bookmark);
            }
        }
    }

    /// Compare against another owner's lists: a missing
    /// other (a failed cast) differs. Each item of the first
    /// list must be found in the other's first list, and the
    /// other's item count must equal the matched count; the
    /// same then holds for the second lists, whose final
    /// comparison uses the count call. Any miss or count
    /// mismatch differs.
    pub fn differs_from(&self, other: Option<&SpellLists>) -> bool {
        let Some(other) = other else { return true };
        for (mine, theirs) in [
            (&self.spells, &other.spells),
            (&self.leveled, &other.leveled),
        ] {
            let mut matched: usize = 0;
            for node in &mine.nodes {
                let Some(item) = node else { continue };
                let found = theirs
                    .nodes
                    .iter()
                    .any(|q| matches!(q, Some(qi) if qi.token == item.token));
                if !found {
                    return true;
                }
                matched += 1;
            }
            if theirs.item_count() != matched {
                return true;
            }
        }
        false
    }

    /// Load both lists from the global load stream: nothing
    /// runs unless the flags carry 16. In block mode the
    /// BLOK tag is read and checked (a mismatch reports
    /// against the current record), the header word is read,
    /// and the block size is verified at the end, reporting
    /// over- and under-runs with or without a current
    /// record. Both lists are cleared, then the counted form
    /// ids are read: spells go to the head of the spell
    /// list; leveled spells are appended unless the stream
    /// version is below 71 and the leveled list already
    /// holds them; anything else is reported as unknown.
    pub fn load<S: SpellLoadStream>(
        &mut self,
        flags: u32,
        stream: &mut S,
        lookup: &dyn Fn(u32) -> Option<LoadedForm>,
    ) {
        if flags & 16 != 0 {
            let mut header: u16 = 0;
            let mut header_at: u32 = 0;
            if stream.block_mode() {
                let mut tag_bytes = [0u8; 4];
                stream.read(&mut tag_bytes);
                if u32::from_le_bytes(tag_bytes) != 0x424c_4f4b {
                    if let Some(record) = stream.current_record() {
                        let editor_id = lookup(record.id)
                            .map(|form| form.editor_id)
                            .unwrap_or_default();
                        stream.report(&LoadReport::BadBlockHeader {
                            form_id: record.id,
                            editor_id,
                            version: record.version,
                            flags: record.flags,
                            line: 1371,
                        });
                    }
                }
                header_at = stream.position();
                let mut header_bytes = [0u8; 2];
                stream.read(&mut header_bytes);
                header = u16::from_le_bytes(header_bytes);
            }
            self.spells.clear();
            self.leveled.clear();
            let mut count_bytes = [0u8; 2];
            stream.read(&mut count_bytes);
            let count = u16::from_le_bytes(count_bytes);
            for _ in 0..count {
                let id = stream.read_form_id();
                match lookup(id) {
                    Some(form) if form.kind == LoadedKind::Spell => {
                        self.spells.add_head(form.item);
                    }
                    Some(form) if form.kind == LoadedKind::Leveled => {
                        let mut accept = true;
                        if stream.version() < 71 && self.leveled.contains(form.item.token) {
                            accept = false;
                        }
                        if accept {
                            self.leveled.add(form.item);
                        }
                    }
                    _ => {
                        stream.report(&LoadReport::UnknownForm { form_id: id });
                    }
                }
            }
            if stream.block_mode() {
                let end = stream.position();
                let expected = header_at.wrapping_add(header as u32);
                let record = stream.current_record().map(|record| {
                    let editor_id = lookup(record.id)
                        .map(|form| form.editor_id)
                        .unwrap_or_default();
                    (record.id, editor_id, record.version, record.flags)
                });
                if end > expected {
                    stream.report(&LoadReport::BlockOverrun {
                        amount: end - expected,
                        record,
                        stream_version: stream.version(),
                        line: 1407,
                    });
                } else if end < expected {
                    stream.report(&LoadReport::BlockUnderrun {
                        amount: expected - end,
                        record,
                        stream_version: stream.version(),
                        line: 1407,
                    });
                }
            }
        }
    }

    /// Load both lists from a form stream: nothing runs
    /// unless the stream is selected. Both lists are
    /// cleared; the counted spell ids are read and their
    /// spells added at the head of the spell list, then the
    /// counted leveled ids likewise. Ids that do not resolve
    /// to the matching kind are dropped silently.
    pub fn load_from_stream<S: FormReadStream>(
        &mut self,
        stream: &mut S,
        lookup: &dyn Fn(u32) -> Option<LoadedForm>,
    ) {
        if !stream.is_selected() {
            return;
        }
        self.spells.clear();
        self.leveled.clear();
        let spell_count = stream.read_count();
        if spell_count > 0 {
            let mut remaining = spell_count;
            loop {
                let id = stream.read_form_id();
                if let Some(form) = lookup(id) {
                    if form.kind == LoadedKind::Spell {
                        self.spells.add_head(form.item);
                    }
                }
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
        let leveled_count = stream.read_count();
        if leveled_count > 0 {
            let mut remaining = leveled_count;
            loop {
                let id = stream.read_form_id();
                if let Some(form) = lookup(id) {
                    if form.kind == LoadedKind::Leveled {
                        self.leveled.add_head(form.item);
                    }
                }
                remaining -= 1;
                if remaining == 0 {
                    break;
                }
            }
        }
    }

    /// Copy another owner's lists into this one: a failed
    /// cast copies nothing. This owner's lists are cleared
    /// first (the list-clear row of this family), then every
    /// item of the source's spell list is added at the head
    /// of the spell list, and every item of its leveled list
    /// at the head of the leveled list. Copying from oneself
    /// therefore leaves both lists empty, as in the
    /// original.
    pub fn copy_from(&mut self, source: Option<&SpellLists>) {
        let Some(source) = source else { return };
        if std::ptr::eq(self, source) {
            self.spells.clear();
            self.leveled.clear();
            return;
        }
        let spells: Vec<Option<SpellItem>> = source.spells.nodes.clone();
        let leveled: Vec<Option<SpellItem>> = source.leveled.nodes.clone();
        self.spells.clear();
        self.leveled.clear();
        for node in &spells {
            if let Some(item) = node {
                self.spells.add_head(*item);
            }
        }
        for node in &leveled {
            if let Some(item) = node {
                self.leveled.add_head(*item);
            }
        }
    }
}

/// The stream info the size row logs against: a form id and
/// the flags dword read at its +5.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpellStreamInfo {
    /// The form id.
    pub form_id: u32,
    /// The flags dword.
    pub flags: u32,
}

/// One size debug log entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellSizeLog {
    /// The computed size, as a word.
    pub size: u16,
    /// The form id from the stream info.
    pub form_id: u32,
    /// The form's editor id.
    pub editor_id: String,
    /// The flags dword from the stream info.
    pub flags: u32,
    /// The line number constant of the call site.
    pub line: u32,
}

/// The collaborators of the size row.
pub struct SpellSizeEnv<'a> {
    /// Whether the stream writes block headers.
    pub header_mode: bool,
    /// Whether the debug log output is enabled.
    pub debug_enabled: bool,
    /// The stream info, when present.
    pub stream_info: Option<SpellStreamInfo>,
    /// The editor-id lookup for a form id.
    pub editor_id: &'a dyn Fn(u32) -> String,
    /// The debug log sink.
    pub debug_log: &'a mut dyn FnMut(&SpellSizeLog),
}

/// The save stream of the list save row.
pub trait SpellSaveStream {
    /// Write bytes at the current position.
    fn write(&mut self, bytes: &[u8]);
    /// Write one form id through the form-id writer.
    fn write_form_id(&mut self, form_id: u32);
    /// The stream's position member.
    fn position(&self) -> u32;
    /// Whether the stream frames records in blocks.
    fn block_mode(&self) -> bool;
    /// Write a word into the stream buffer at `position`.
    fn write_word_at(&mut self, position: u32, value: u16);
    /// Whether the debug log output is enabled.
    fn debug_enabled(&self) -> bool;
    /// The debug form info, when present.
    fn debug_info(&self) -> Option<SpellStreamInfo>;
    /// The debug name of the form with the given id.
    fn form_debug_name(&self, form_id: u32) -> String;
    /// Emit the save debug log entry.
    fn debug_log(&mut self, entry: &SpellSaveLog);
}

/// One save debug log entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpellSaveLog {
    /// The bytes written for the block.
    pub size: u32,
    /// The debug form's id.
    pub form_id: u32,
    /// The debug form's name.
    pub name: String,
    /// The flags dword from the debug form.
    pub flags: u32,
    /// The line number constant of the call site.
    pub line: u32,
}

/// The bookmark stream of the list write row: its flags
/// word (read at the stream's +0x17), reference writes, and
/// bookmarks.
pub trait BookmarkListStream {
    /// The flags word read at the stream's +0x17.
    fn flags_word(&self) -> u32;
    /// Write one reference.
    fn write_reference(&mut self, reference: usize);
    /// Take a bookmark at the current position.
    fn bookmark(&mut self) -> u32;
    /// Backpatch a bookmark with a count value.
    fn backpatch(&mut self, value: u32, bookmark: u32);
}

/// The kind of a looked-up form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadedKind {
    /// A spell item.
    Spell,
    /// A leveled spell.
    Leveled,
    /// Any other form.
    Other,
}

/// A looked-up form: its kind, its spell item view, and its
/// editor id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedForm {
    /// The form kind.
    pub kind: LoadedKind,
    /// The form as a spell item.
    pub item: SpellItem,
    /// The form's editor id.
    pub editor_id: String,
}

/// The current record of a load stream.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoadRecord {
    /// The record's form id.
    pub id: u32,
    /// The record's version.
    pub version: u32,
    /// The record's flags dword.
    pub flags: u32,
}

/// The diagnostics reports of the load row, carrying the
/// arguments the original passes to its report call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LoadReport {
    /// The block tag did not match, against a current
    /// record.
    BadBlockHeader {
        /// The record's form id.
        form_id: u32,
        /// The form's editor id.
        editor_id: String,
        /// The record's version.
        version: u32,
        /// The record's flags dword.
        flags: u32,
        /// The line number constant of the call site.
        line: u32,
    },
    /// A read form id resolved to neither spell kind.
    UnknownForm {
        /// The unresolved form id.
        form_id: u32,
    },
    /// The block ran past its declared size.
    BlockOverrun {
        /// The excess byte count.
        amount: u32,
        /// The current record (id, editor id, version,
        /// flags), when one is present.
        record: Option<(u32, String, u32, u32)>,
        /// The stream version, used when no record is
        /// present.
        stream_version: u32,
        /// The line number constant of the call site.
        line: u32,
    },
    /// The block ended short of its declared size.
    BlockUnderrun {
        /// The missing byte count.
        amount: u32,
        /// The current record, as in the overrun report.
        record: Option<(u32, String, u32, u32)>,
        /// The stream version, as in the overrun report.
        stream_version: u32,
        /// The line number constant of the call site.
        line: u32,
    },
}

/// The global load stream of the load row.
pub trait SpellLoadStream {
    /// Whether the stream frames records in blocks.
    fn block_mode(&self) -> bool;
    /// Read bytes at the current position.
    fn read(&mut self, bytes: &mut [u8]);
    /// Read one form id through the form-id reader.
    fn read_form_id(&mut self) -> u32;
    /// The stream's position member.
    fn position(&self) -> u32;
    /// The stream's current record, when present.
    fn current_record(&self) -> Option<LoadRecord>;
    /// The stream version number.
    fn version(&self) -> u32;
    /// Emit one diagnostics report.
    fn report(&mut self, report: &LoadReport);
}

/// The form stream of the stream load row.
pub trait FormReadStream {
    /// Whether the stream is selected.
    fn is_selected(&self) -> bool;
    /// Read one entry count.
    fn read_count(&mut self) -> i32;
    /// Read one form id.
    fn read_form_id(&mut self) -> u32;
}

/// The player side of the add rows: the player character's
/// spell list identity, the global block flag, and the
/// player-add call.
pub struct PlayerEnv<'a> {
    /// The player spell list's identity, when the player
    /// base and its list exist.
    pub player_list: Option<usize>,
    /// The global block flag at the manager's +0x5a6.
    pub blocked: bool,
    /// The player-add call, with the added item's token.
    pub on_player_add: &'a mut dyn FnMut(usize),
}

/// The owner of the add rows: its identity, its spell list
/// (at +0x04 in the add-spell row) and its leveled list (at
/// +0x0c in the add-leveled row).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpellListOwner {
    /// This owner's identity token.
    pub identity: usize,
    /// The spell list.
    pub spells: SpellList,
    /// The leveled-spell list.
    pub leveled: SpellList,
}

/// A form as the add-form row receives it, after its two
/// casts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellFormKind {
    /// The form cast to a spell item.
    Spell(SpellItem),
    /// The form cast to a leveled spell.
    Leveled(SpellItem),
    /// Neither cast succeeded; the token is the form's.
    Other(usize),
}

impl SpellFormKind {
    /// The form's identity token.
    pub fn token(&self) -> usize {
        match self {
            SpellFormKind::Spell(item) | SpellFormKind::Leveled(item) => item.token,
            SpellFormKind::Other(token) => *token,
        }
    }
}

impl SpellListOwner {
    /// Add a spell: a missing item fails. An item already
    /// in the spell list fails. Otherwise the item is
    /// added; when this list is the player's list and the
    /// global block flag is clear, the player-add call runs
    /// with the item.
    pub fn add_spell(&mut self, item: Option<SpellItem>, env: &mut PlayerEnv<'_>) -> bool {
        let Some(item) = item else { return false };
        if self.spells.contains(item.token) {
            return false;
        }
        self.spells.add(item);
        if env.player_list == Some(self.identity) && !env.blocked {
            (env.on_player_add)(item.token);
        }
        true
    }

    /// Add a leveled spell: a missing spell fails; the
    /// player's own list always fails; a spell already in
    /// the leveled list fails. Otherwise the spell is
    /// added.
    pub fn add_leveled(&mut self, spell: Option<SpellItem>, env: &PlayerEnv<'_>) -> bool {
        add_leveled_to(&mut self.leveled, self.identity, spell, env.player_list)
    }

    /// Add a form: with the global block flag set, the form
    /// goes through the add-spell row directly (whatever
    /// its kind) and the row reports success. Otherwise a
    /// spell goes to the add-spell row, a leveled spell to
    /// the add-leveled row, and any other form fails.
    pub fn add_form(&mut self, form: SpellFormKind, env: &mut PlayerEnv<'_>) -> bool {
        if env.blocked {
            let item = SpellItem::from_token(form.token());
            self.add_spell(Some(item), env);
            return true;
        }
        match form {
            SpellFormKind::Spell(item) => self.add_spell(Some(item), env),
            SpellFormKind::Leveled(item) => self.add_leveled(Some(item), env),
            SpellFormKind::Other(_) => false,
        }
    }
}

/// The add-leveled row's core, shared with the resolve
/// row (which calls it on its own leveled list): a missing
/// spell fails; the player's own list always fails; a
/// spell already in the list fails. Otherwise the spell
/// is added.
fn add_leveled_to(
    list: &mut SpellList,
    identity: usize,
    spell: Option<SpellItem>,
    player_list: Option<usize>,
) -> bool {
    let Some(spell) = spell else { return false };
    if player_list == Some(identity) {
        return false;
    }
    if list.contains(spell.token) {
        return false;
    }
    list.add(spell);
    true
}

/// One list of the list-clear row: its nodes as item
/// tokens, the head node first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrainList {
    /// The nodes, in list order.
    pub nodes: Vec<Option<usize>>,
}

/// Drain one list the way the clear row does: while the
/// head node holds an item, the next node's item and link
/// move into the head and the next node is retired through
/// the seam (its own clear, then its free); with no next
/// node the head's item is simply cleared. The head node
/// itself always survives, emptied.
pub fn drain_list(list: &mut DrainList, retire: &mut dyn FnMut(Option<usize>)) {
    while !list.nodes.is_empty() && list.nodes[0].is_some() {
        if list.nodes.len() > 1 {
            let next_item = list.nodes[1];
            list.nodes[0] = next_item;
            list.nodes.remove(1);
            retire(next_item);
        } else {
            list.nodes[0] = None;
        }
    }
}

/// The owner of the list-clear row: its two embedded lists,
/// at +0x04 and +0x0c.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DrainPair {
    /// The first list.
    pub first: DrainList,
    /// The second list.
    pub second: DrainList,
}

impl DrainPair {
    /// Clear both lists, the first, then the second.
    pub fn clear_both(&mut self, retire: &mut dyn FnMut(Option<usize>)) {
        drain_list(&mut self.first, retire);
        drain_list(&mut self.second, retire);
    }
}

/// The stored list of the resolve row: its nodes hold the
/// stored form id (before resolution) or the resolved
/// spell's token (after).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolveList {
    /// The nodes, in list order.
    pub nodes: Vec<Option<u32>>,
}

impl ResolveList {
    /// The head-removal of the resolve walk: the next
    /// node's contents move into the node at `index` and
    /// the next node is dropped; with no next node the
    /// node's item is cleared.
    fn remove_head_at(&mut self, index: usize) {
        if index + 1 < self.nodes.len() {
            self.nodes[index] = self.nodes[index + 1];
            self.nodes.remove(index + 1);
        } else {
            self.nodes[index] = None;
        }
    }
}

/// The form owner argument of the resolve row: its file,
/// its name state, its editor id, and its form id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolveOwnerInfo {
    /// The owner's file token, from its file call.
    pub file: Option<u32>,
    /// Whether the owner has a name for the warning.
    pub has_name: bool,
    /// The owner's editor id.
    pub editor_id: String,
    /// The owner's form id.
    pub form_id: u32,
}

/// The diagnostics reports of the resolve row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolveReport {
    /// The owner has a name: the missing id and the
    /// owner's editor id.
    Named {
        /// The missing form id.
        form_id: u32,
        /// The owner's editor id.
        editor_id: String,
    },
    /// The owner has no name: the missing id and the
    /// owner's form id.
    Unnamed {
        /// The missing form id.
        form_id: u32,
        /// The owner's form id.
        owner_form_id: u32,
    },
    /// There is no owner: the missing id alone.
    UnknownOwner {
        /// The missing form id.
        form_id: u32,
    },
}

/// The collaborators of the resolve row.
pub struct ResolveEnv<'a> {
    /// The id remap call (stored id, owner file) — it may
    /// rewrite the id.
    pub remap_id: &'a dyn Fn(u32, Option<u32>) -> u32,
    /// The form lookup for an id.
    pub lookup: &'a dyn Fn(u32) -> Option<LoadedForm>,
    /// The player spell list's identity.
    pub player_list: Option<usize>,
    /// The player base form's identity.
    pub player_base_form: Option<usize>,
    /// The global block flag.
    pub blocked: bool,
    /// The player-add call.
    pub on_player_add: &'a mut dyn FnMut(usize),
    /// The diagnostics report seam.
    pub report: &'a mut dyn FnMut(&ResolveReport),
}

/// The owner of the resolve row: its identity, its stored
/// spell list, its leveled list, and whether it passes the
/// actor-base cast.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpellResolveOwner {
    /// This owner's identity token.
    pub identity: usize,
    /// The stored spell list.
    pub spells: ResolveList,
    /// The leveled-spell list.
    pub leveled: SpellList,
    /// Whether this owner casts to an actor base.
    pub is_actor_base: bool,
}

impl SpellResolveOwner {
    /// Resolve the stored spell list against an owner: the
    /// owner's file is fetched first (a missing owner means
    /// no file). The walk runs while the current node holds
    /// an item: the stored id is remapped through the
    /// owner's file and looked up. A missing form removes
    /// the node (the head-removal when a next node exists
    /// or there is no previous node; the after-previous
    /// removal otherwise, continuing at the previous node's
    /// next) and reports against the owner. A spell replaces
    /// the node's item, runs the player-add call when this
    /// owner is the player's base form, and advances with
    /// the node as the new previous. Any other form removes
    /// the node the same way, and a leveled spell then goes
    /// through the add-leveled row.
    pub fn resolve_spells(
        &mut self,
        owner: Option<&ResolveOwnerInfo>,
        env: &mut ResolveEnv<'_>,
    ) {
        let file = owner.and_then(|owner| owner.file);
        let mut previous: Option<usize> = None;
        let mut current: Option<usize> = if self.spells.nodes.is_empty() {
            None
        } else {
            Some(0)
        };
        while let Some(index) = current {
            let Some(stored) = self.spells.nodes[index] else {
                break;
            };
            let id = (env.remap_id)(stored, file);
            match (env.lookup)(id) {
                None => {
                    current = self.remove_for_resolve(index, previous);
                    match owner {
                        Some(owner) if owner.has_name => {
                            (env.report)(&ResolveReport::Named {
                                form_id: id,
                                editor_id: owner.editor_id.clone(),
                            });
                        }
                        Some(owner) => {
                            (env.report)(&ResolveReport::Unnamed {
                                form_id: id,
                                owner_form_id: owner.form_id,
                            });
                        }
                        None => {
                            (env.report)(&ResolveReport::UnknownOwner { form_id: id });
                        }
                    }
                }
                Some(form) if form.kind == LoadedKind::Spell => {
                    self.spells.nodes[index] = Some(form.item.token as u32);
                    if self.is_actor_base && env.player_base_form == Some(self.identity) {
                        (env.on_player_add)(form.item.token);
                    }
                    previous = Some(index);
                    current = if index + 1 < self.spells.nodes.len() {
                        Some(index + 1)
                    } else {
                        None
                    };
                }
                Some(form) => {
                    let leveled = if form.kind == LoadedKind::Leveled {
                        Some(form.item)
                    } else {
                        None
                    };
                    current = self.remove_for_resolve(index, previous);
                    if let Some(leveled) = leveled {
                        add_leveled_to(
                            &mut self.leveled,
                            self.identity,
                            Some(leveled),
                            env.player_list,
                        );
                    }
                }
            }
        }
    }

    /// Remove the node at `index` in the resolve walk's two
    /// shapes and return the next current index.
    fn remove_for_resolve(
        &mut self,
        index: usize,
        previous: Option<usize>,
    ) -> Option<usize> {
        if index + 1 < self.spells.nodes.len() || previous.is_none() {
            self.spells.remove_head_at(index);
            Some(index)
        } else {
            self.spells.nodes.remove(index);
            if index < self.spells.nodes.len() {
                Some(index)
            } else {
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn item(token: usize, form_id: u32, flags: u32) -> SpellItem {
        SpellItem {
            token,
            form_id,
            flags,
        }
    }

    fn lists(spells: Vec<Option<SpellItem>>, leveled: Vec<Option<SpellItem>>) -> SpellLists {
        SpellLists {
            spells: SpellList { nodes: spells },
            leveled: SpellList { nodes: leveled },
        }
    }

    #[test]
    fn report_unflagged_walks_until_empty_node() {
        let lists = lists(
            vec![Some(item(1, 10, 0)), None, Some(item(2, 11, 0))],
            vec![Some(item(3, 12, 0x20)), Some(item(4, 13, 0))],
        );
        let seen = RefCell::new(Vec::new());
        lists.report_unflagged(&mut |tag, id| seen.borrow_mut().push((tag, id)));
        assert_eq!(
            *seen.borrow(),
            vec![(0x4f4c_5053, 10), (0x4f4c_5053, 13)]
        );
    }

    #[test]
    fn saved_size_counts_items() {
        let lists = lists(
            vec![Some(item(1, 0, 0)), None, Some(item(2, 0, 0))],
            vec![Some(item(3, 0, 0))],
        );
        let logs = RefCell::new(Vec::new());
        let mut env = SpellSizeEnv {
            header_mode: true,
            debug_enabled: true,
            stream_info: Some(SpellStreamInfo {
                form_id: 77,
                flags: 5,
            }),
            editor_id: &|id| format!("ed{id}"),
            debug_log: &mut |log| logs.borrow_mut().push(log.clone()),
        };
        // 6 + 2 + 2*4 + 1*4 = 20.
        assert_eq!(lists.saved_size(0x10, &mut env), 20);
        assert_eq!(lists.saved_size(0, &mut env), 0);
        assert_eq!(logs.borrow().len(), 1);
        assert_eq!(logs.borrow()[0].line, 0x51b);
        assert_eq!(logs.borrow()[0].size, 20);
    }

    #[test]
    fn add_rows_gates() {
        let mut owner = SpellListOwner {
            identity: 42,
            ..Default::default()
        };
        let added = RefCell::new(Vec::new());
        let mut env = PlayerEnv {
            player_list: Some(42),
            blocked: false,
            on_player_add: &mut |token| added.borrow_mut().push(token),
        };
        assert!(owner.add_spell(Some(item(7, 0, 0)), &mut env));
        assert_eq!(*added.borrow(), vec![7]);
        assert!(!owner.add_spell(Some(item(7, 0, 0)), &mut env));
        assert!(!owner.add_spell(None, &mut env));
        // The player's own list refuses leveled spells.
        assert!(!owner.add_leveled(Some(item(8, 0, 0)), &env));
        // Blocked: add_form forces the spell path and succeeds.
        let mut blocked_env = PlayerEnv {
            player_list: Some(99),
            blocked: true,
            on_player_add: &mut |_| {},
        };
        assert!(owner.add_form(SpellFormKind::Other(1234), &mut blocked_env));
        assert!(owner.spells.contains(1234));
    }

    #[test]
    fn differs_from_checks_membership_and_counts() {
        let a = lists(
            vec![Some(item(1, 0, 0)), Some(item(2, 0, 0))],
            vec![],
        );
        let b = lists(
            vec![Some(item(2, 0, 0)), Some(item(1, 0, 0))],
            vec![],
        );
        assert!(!a.differs_from(Some(&b)));
        let c = lists(vec![Some(item(1, 0, 0))], vec![]);
        assert!(a.differs_from(Some(&c)));
        assert!(a.differs_from(None));
    }

    #[test]
    fn drain_list_retires_in_order() {
        let mut pair = DrainPair {
            first: DrainList {
                nodes: vec![Some(10), Some(11), Some(12)],
            },
            second: DrainList {
                nodes: vec![Some(20)],
            },
        };
        let retired = RefCell::new(Vec::new());
        pair.clear_both(&mut |item| retired.borrow_mut().push(item));
        assert_eq!(*retired.borrow(), vec![Some(11), Some(12)]);
        assert_eq!(pair.first.nodes, vec![None]);
        assert_eq!(pair.second.nodes, vec![None]);
    }

    #[test]
    fn copy_from_reverses_into_head() {
        let source = lists(
            vec![Some(item(1, 0, 0)), Some(item(2, 0, 0))],
            vec![Some(item(3, 0, 0))],
        );
        let mut target = lists(vec![Some(item(9, 0, 0))], vec![]);
        target.copy_from(Some(&source));
        assert_eq!(
            target.spells.nodes,
            vec![Some(item(2, 0, 0)), Some(item(1, 0, 0))]
        );
        assert_eq!(target.leveled.nodes, vec![Some(item(3, 0, 0))]);
        target.copy_from(None);
        assert_eq!(target.spells.nodes.len(), 2);
    }

    struct MockSaveStream {
        bytes: Vec<u8>,
        ids: Vec<u32>,
        patches: Vec<(u32, u16)>,
        block: bool,
    }
    impl SpellSaveStream for MockSaveStream {
        fn write(&mut self, bytes: &[u8]) {
            self.bytes.extend_from_slice(bytes);
        }
        fn write_form_id(&mut self, form_id: u32) {
            self.ids.push(form_id);
        }
        fn position(&self) -> u32 {
            self.bytes.len() as u32 + (self.ids.len() * 4) as u32
        }
        fn block_mode(&self) -> bool {
            self.block
        }
        fn write_word_at(&mut self, position: u32, value: u16) {
            self.patches.push((position, value));
        }
        fn debug_enabled(&self) -> bool {
            false
        }
        fn debug_info(&self) -> Option<SpellStreamInfo> {
            None
        }
        fn form_debug_name(&self, _form_id: u32) -> String {
            String::new()
        }
        fn debug_log(&mut self, _entry: &SpellSaveLog) {}
    }

    #[test]
    fn save_writes_count_and_ids() {
        let lists = lists(
            vec![Some(item(1, 100, 0)), None, Some(item(2, 101, 0))],
            vec![Some(item(3, 102, 0))],
        );
        let mut stream = MockSaveStream {
            bytes: vec![],
            ids: vec![],
            patches: vec![],
            block: true,
        };
        lists.save(0x10, &mut stream);
        assert_eq!(stream.ids, vec![100, 101, 102]);
        // Count patch at position 6 (tag 4 + header word 2), value 3;
        // header patch at 4 with the total span.
        assert_eq!(stream.patches[0], (6, 3));
        assert_eq!(stream.patches[1].0, 4);
        lists.save(0, &mut stream);
        assert_eq!(stream.ids.len(), 3);
    }
}
