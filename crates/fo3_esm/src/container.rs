//! Container component: the ordered entry list carried by container
//! forms — each entry a count, a form (an ID before resolution, the
//! resolved form afterwards) and an optional extra-data list — together
//! with its save, comparison, weight, selection, add/merge, resolve and
//! dedup behaviour, the timed-item and change-export lists that share
//! its list shape, and the swapped-pair record list.
//!
//! The lists are plain data. Everything that belongs to the extra-data
//! subsystem, the form registry, the save stream or the global
//! managers is reached through the small host traits and closures
//! below, so the element-level behaviour of the original component is
//! preserved without depending on those subsystems being ported first.

use crate::biped_model::BipedModel;

/// Chunk tag of one entry's saved record.
const TAG_ENTRY_RECORD: u32 = 0x4F54_4E43;
/// Value handed to the change-export destination's sink when the
/// exported entries changed something.
const EXPORT_SINK_VALUE: u32 = 0x0800_0000;

/// An extra-data list attached to a container entry, as this component
/// sees it: an opaque token. Its own operations (emptiness test,
/// difference test, copy, save, resolve) belong to the extra-data
/// subsystem and are reached through the host traits below.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EntryExtra {
    /// Opaque token identifying the extra-data list.
    pub token: u32,
}

/// The extra-data operations the container rows use.
pub trait ContainerExtraHost {
    /// Whether the extra-data list is empty (its own emptiness test).
    fn extra_is_empty(&mut self, extra: &EntryExtra) -> bool;
    /// Whether two extra-data lists differ (its own difference test:
    /// true when they differ).
    fn extra_differs(&mut self, first: &EntryExtra, second: &EntryExtra) -> bool;
    /// A copy of an extra-data list, as a newly created list holding
    /// the same contents.
    fn extra_copy(&mut self, extra: &EntryExtra) -> EntryExtra;
}

/// One container entry: a count, a form and an optional extra-data
/// list, in the entry's stored order. The form field holds the form's
/// ID before resolution and the resolved form token afterwards; a zero
/// form field after resolution marks an entry that could not be
/// resolved.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerEntry {
    /// Entry count (signed; weight and totals use its absolute value).
    pub count: i32,
    /// Form ID before resolution, resolved form token afterwards.
    pub form: u32,
    /// Extra-data list, when the entry carries one.
    pub extra: Option<EntryExtra>,
}

/// The save stream and form-field reads as the container's save uses
/// them.
pub trait ContainerSaveHost {
    /// Whether saved blocks are byte-swapped (the stream's global
    /// byte-swap mode).
    fn byte_swap_enabled(&self) -> bool;
    /// Write one tagged block of raw bytes.
    fn write_block(&mut self, tag: u32, data: &[u8]);
    /// The form ID stored on a form.
    fn form_id_of(&self, form: u32) -> u32;
    /// The flags word stored on a form.
    fn form_flags_of(&self, form: u32) -> u32;
    /// Save one extra-data list (its own save entry point).
    fn save_extra(&mut self, extra: &EntryExtra);
}

impl ContainerEntry {
    /// Save this entry: an eight-byte record holding the form's ID
    /// first and the entry's count second, written under the entry
    /// record tag; when the stream's byte-swap mode is on, both words
    /// of the written copy are byte-swapped. Afterwards the entry's
    /// extra-data list is saved, when it has one.
    pub fn save(&self, host: &mut dyn ContainerSaveHost) {
        let mut record = [0u8; 8];
        record[0..4].copy_from_slice(&host.form_id_of(self.form).to_le_bytes());
        record[4..8].copy_from_slice(&self.count.to_le_bytes());
        if host.byte_swap_enabled() {
            record[0..4].reverse();
            record[4..8].reverse();
        }
        host.write_block(TAG_ENTRY_RECORD, &record);
        if let Some(extra) = &self.extra {
            host.save_extra(extra);
        }
    }

    /// Resolve this entry against an owning form: the entry's form ID
    /// is fixed up through the owner's file source, the fixed-up ID is
    /// looked up in the form registry (the lookup's result is the
    /// resolved form token, zero when the form is missing or is not of
    /// the expected type), and a failed resolution reports the
    /// container-object diagnostic for the owner — by name when the
    /// owner has one, by the owner's own form ID when it does not, and
    /// as an unknown owner when there is no owner. Afterwards the
    /// entry's extra-data list is resolved, when it has one.
    pub fn resolve(&mut self, owner: Option<u32>, host: &mut dyn ContainerResolveHost) {
        let mut form_id = self.form;
        let source = host.owner_source(owner);
        host.fixup_form_id(&mut form_id, source);
        self.form = host.lookup_form(form_id);
        if self.form == 0 {
            match owner {
                None => host.report(format!(
                    "MASTERFILE: Unable to find container object ({form_id:08X}) on unknown owner."
                )),
                Some(owner) if host.owner_has_name(owner) => {
                    let name = host.owner_name(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find container object ({form_id:08X}) on owner object \"{name}\"."
                    ));
                }
                Some(owner) => {
                    let owner_id = host.owner_form_id(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find container object ({form_id:08X}) on owner object ({owner_id:08X})."
                    ));
                }
            }
        }
        if let Some(extra) = &mut self.extra {
            host.resolve_extra(extra, owner);
        }
    }
}

/// The form registry, ID fixup and diagnostics side of the entry
/// resolve.
pub trait ContainerResolveHost {
    /// The file source of an owning form (its own source getter,
    /// called with the "any file" selector).
    fn owner_source(&mut self, owner: Option<u32>) -> u32;
    /// Fix a form ID up against a file source, in place.
    fn fixup_form_id(&mut self, form_id: &mut u32, source: u32);
    /// Look a form ID up in the form registry and cast it to the
    /// entry's form type; zero when there is no such form or the cast
    /// fails.
    fn lookup_form(&mut self, form_id: u32) -> u32;
    /// Whether an owning form has a name.
    fn owner_has_name(&mut self, owner: u32) -> bool;
    /// An owning form's name.
    fn owner_name(&mut self, owner: u32) -> String;
    /// An owning form's own form ID.
    fn owner_form_id(&mut self, owner: u32) -> u32;
    /// Hand a fully formatted diagnostic message to the diagnostics
    /// sink.
    fn report(&mut self, message: String);
    /// Resolve one extra-data list against the owning form (its own
    /// resolve entry point).
    fn resolve_extra(&mut self, extra: &mut EntryExtra, owner: Option<u32>);
}

/// A container: the ordered list of its entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Container {
    /// Entries in list order.
    pub entries: Vec<ContainerEntry>,
}

impl Container {
    /// Save every entry whose form does not carry the form flags'
    /// bit 5, in list order.
    pub fn save_entries(&self, host: &mut dyn ContainerSaveHost) {
        for entry in &self.entries {
            if (host.form_flags_of(entry.form) >> 5) & 1 == 0 {
                entry.save(host);
            }
        }
    }

    /// Whether this container differs from another container: a missing
    /// other container (not a container) always differs. Otherwise
    /// every entry here must find a matching entry there — same count,
    /// same form, and extra-data lists matching under the extra rules
    /// (a present non-empty list never matches a missing one, and two
    /// present lists match only when they do not differ) — and the
    /// number of entries there must equal the number matched here.
    pub fn differs_from(
        &self,
        other: Option<&Container>,
        host: &mut dyn ContainerExtraHost,
    ) -> bool {
        let Some(other) = other else {
            return true;
        };
        let mut matched = 0usize;
        for mine in &self.entries {
            let mut found = false;
            for theirs in &other.entries {
                if theirs.count != mine.count || theirs.form != mine.form {
                    continue;
                }
                if let Some(their_extra) = &theirs.extra {
                    if !host.extra_is_empty(their_extra) && mine.extra.is_none() {
                        continue;
                    }
                }
                if theirs.extra.is_none() {
                    if let Some(my_extra) = &mine.extra {
                        if !host.extra_is_empty(my_extra) {
                            continue;
                        }
                    }
                }
                if let (Some(their_extra), Some(my_extra)) = (&theirs.extra, &mine.extra) {
                    if host.extra_differs(their_extra, my_extra) {
                        continue;
                    }
                }
                matched += 1;
                found = true;
                break;
            }
            if !found {
                return true;
            }
        }
        other.entries.len() != matched
    }

    /// The container's total weight: for every entry whose form does
    /// not carry the form flags' bit 5, the form's item weight times
    /// the absolute value of the entry's count, accumulated in list
    /// order.
    pub fn total_weight(
        &self,
        form_flags_of: &dyn Fn(u32) -> u32,
        item_weight: &dyn Fn(u32) -> f32,
    ) -> f32 {
        let mut total = 0.0f32;
        for entry in &self.entries {
            if (form_flags_of(entry.form) >> 5) & 1 == 0 {
                total += item_weight(entry.form) * entry.count.wrapping_abs() as f32;
            }
        }
        total
    }

    /// Whether any entry holds the given form value.
    pub fn contains_form(&self, form: u32) -> bool {
        self.entries.iter().any(|entry| entry.form == form)
    }

    /// Multiply every entry's count by the given factor, in list
    /// order.
    pub fn scale_counts(&mut self, factor: i32) {
        for entry in &mut self.entries {
            entry.count = entry.count.wrapping_mul(factor);
        }
    }

    /// The total count of entries holding the given form value.
    pub fn count_for_form(&self, form: u32) -> i32 {
        let mut total = 0i32;
        for entry in &self.entries {
            if entry.form == form {
                total = total.wrapping_add(entry.count);
            }
        }
        total
    }

    /// Add `count` of `form` to the container, merging into an
    /// existing entry when one matches: an entry matches when it holds
    /// the same form and its extra-data list matches the given one
    /// under the extra rules (a present list on one side requires the
    /// other side's list to be present and not differing; a missing
    /// list on the entry side requires no given list). A merged entry's
    /// count grows by `count`. When nothing matches, a new entry is
    /// appended holding a copy of the given extra-data list. A zero
    /// form or a zero count adds nothing. Returns the index of the
    /// merged or new entry, or None when nothing was added.
    pub fn add_entry(
        &mut self,
        form: u32,
        count: i32,
        extra: Option<&EntryExtra>,
        host: &mut dyn ContainerExtraHost,
    ) -> Option<usize> {
        if form == 0 || count == 0 {
            return None;
        }
        for (index, entry) in self.entries.iter_mut().enumerate() {
            if entry.form != form {
                continue;
            }
            match (&entry.extra, extra) {
                (Some(_), None) => continue,
                (Some(entry_extra), Some(given)) => {
                    if host.extra_differs(entry_extra, given) {
                        continue;
                    }
                }
                (None, Some(_)) => continue,
                (None, None) => {}
            }
            entry.count = entry.count.wrapping_add(count);
            return Some(index);
        }
        let stored_extra = extra.map(|given| host.extra_copy(given));
        self.entries.push(ContainerEntry {
            count,
            form,
            extra: stored_extra,
        });
        Some(self.entries.len() - 1)
    }

    /// Add every record of another entry list to this container, in
    /// list order, through the add-or-merge entry operation: each
    /// record contributes its form (its second field), its count (its
    /// first field) and its extra-data list (its third field).
    pub fn add_entries_from(
        &mut self,
        records: &[ContainerAddRecord],
        host: &mut dyn ContainerExtraHost,
    ) {
        for record in records {
            self.add_entry(record.form, record.count, record.extra.as_ref(), host);
        }
    }

    /// Resolve every entry against an owning form and drop the entries
    /// whose form field is zero afterwards (the entries that could not
    /// be resolved), preserving the order of the rest.
    pub fn resolve_entries(&mut self, owner: Option<u32>, host: &mut dyn ContainerResolveHost) {
        let mut index = 0;
        while index < self.entries.len() {
            self.entries[index].resolve(owner, host);
            if self.entries[index].form == 0 {
                self.entries.remove(index);
            } else {
                index += 1;
            }
        }
    }

    /// The best weapon form among the entries, by an evaluator's
    /// score: each entry's form is cast to a weapon form, the weapons
    /// are scored, and the strictly highest score wins; the best score
    /// starts at the most negative float value, so an unscored
    /// container yields zero (no weapon).
    pub fn best_weapon(
        &self,
        cast_to_weapon: &dyn Fn(u32) -> Option<u32>,
        score: &dyn Fn(u32) -> f32,
    ) -> u32 {
        let mut best = -f32::MAX;
        let mut result = 0u32;
        for entry in &self.entries {
            if let Some(weapon) = cast_to_weapon(entry.form) {
                let value = score(weapon);
                if value > best {
                    best = value;
                    result = weapon;
                }
            }
        }
        result
    }

    /// The best armour form among the entries, by a scorer's score:
    /// each entry's form is cast to an armour form; an armour is
    /// skipped when the slot mask is -1 or when its biped component
    /// does not carry the mask's slot flag; the remaining armours are
    /// scored and the strictly highest score wins, starting from the
    /// most negative float value.
    pub fn best_armor(
        &self,
        mask: i32,
        cast_to_armor: &dyn Fn(u32) -> Option<(u32, BipedModel)>,
        score: &dyn Fn(u32) -> f32,
    ) -> u32 {
        let mut best = -f32::MAX;
        let mut result = 0u32;
        for entry in &self.entries {
            let Some((armor, biped)) = cast_to_armor(entry.form) else {
                continue;
            };
            if mask == -1 {
                continue;
            }
            if !biped.flag_is_set_or_inherited(mask, false, None) {
                continue;
            }
            let value = score(armor);
            if value > best {
                best = value;
                result = armor;
            }
        }
        result
    }

    /// A deduplicated copy of this container's entry list: the entries
    /// are first stacked head-first (so the copy runs in reverse list
    /// order), then, walking the copy in order, every later entry
    /// whose form equals an earlier entry's form is removed.
    pub fn deduplicated_copy(&self) -> Container {
        let mut entries: Vec<ContainerEntry> = Vec::with_capacity(self.entries.len());
        for entry in &self.entries {
            entries.insert(0, entry.clone());
        }
        let mut index = 0;
        while index < entries.len() {
            let mut other = index + 1;
            while other < entries.len() {
                if entries[other].form == entries[index].form {
                    entries.remove(other);
                } else {
                    other += 1;
                }
            }
            index += 1;
        }
        Container { entries }
    }
}

/// One record of a foreign entry list as the container's add-from-list
/// operation reads it: count first, form second, extra-data list third.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContainerAddRecord {
    /// Record count.
    pub count: i32,
    /// Record form.
    pub form: u32,
    /// Record extra-data list, when present.
    pub extra: Option<EntryExtra>,
}

/// Whether a target object's stored category (the field at +0x0C) is
/// 15; a missing object is not.
pub fn target_category_is_fifteen(object: Option<&TargetObjectView>) -> bool {
    match object {
        Some(object) => object.category == 0xF,
        None => false,
    }
}

/// A target object as the category test sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TargetObjectView {
    /// Stored category value (at +0x0C).
    pub category: u32,
}

/// The display name of a form: the name string of the form's full-name
/// component when the form has one and it holds a string, and the
/// empty string otherwise. `name_of` performs the full-name cast and
/// returns the component's string, when present.
pub fn form_display_name(form: u32, name_of: &dyn Fn(u32) -> Option<String>) -> String {
    name_of(form).unwrap_or_default()
}

/// One timed item: two stored fields and an optional timer object (an
/// opaque token) at its third field.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimedItem {
    /// First stored field.
    pub first: u32,
    /// Second stored field.
    pub second: u32,
    /// Timer object token, when the item carries a timer.
    pub timer: Option<u32>,
}

/// The timer objects of the timed-item list, as its tick uses them.
pub trait TimedItemTimerHost {
    /// Create a timer object and return its token.
    fn create_timer(&mut self) -> u32;
    /// Advance a timer object by the given step.
    fn tick_timer(&mut self, timer: u32, step: f32);
    /// Whether a timer object has finished (its own finished test).
    fn timer_finished(&mut self, timer: u32) -> bool;
    /// Destroy a timer object.
    fn destroy_timer(&mut self, timer: u32);
}

/// A list of timed items.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TimedItemList {
    /// Items in list order.
    pub items: Vec<TimedItem>,
}

impl TimedItemList {
    /// Advance every item's timer by the given step, in list order: an
    /// item without a timer first gets one created; a timer that has
    /// finished after the step is destroyed and the item's timer field
    /// is cleared.
    pub fn tick_timers(&mut self, step: f32, host: &mut dyn TimedItemTimerHost) {
        for item in &mut self.items {
            if item.timer.is_none() {
                item.timer = Some(host.create_timer());
            }
            let timer = item.timer.expect("timer just ensured");
            host.tick_timer(timer, step);
            if host.timer_finished(timer) {
                host.destroy_timer(timer);
                item.timer = None;
            }
        }
    }
}

/// One change-export entry: an ID (whose low word is the short ID), a
/// key and an optional target (an opaque token), in stored order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChangeEntry {
    /// Entry ID; the low word is used as the short ID.
    pub id: u32,
    /// Entry key.
    pub key: u32,
    /// Target token, when the entry carries one.
    pub target: Option<u32>,
}

/// The destination of a change export, as the export uses it.
pub trait ChangeExportDest {
    /// Register one exported object under an entry's key and ID.
    fn register(&mut self, key: u32, object: u32, id: u32);
    /// The destination's notification sink token, when it has one.
    fn sink(&self) -> Option<u32>;
}

/// The object factory, target attach and global-manager side of the
/// change export.
pub trait ChangeExportHost {
    /// Create an export object (a 28-byte object) and return its
    /// token.
    fn create_object(&mut self) -> u32;
    /// Initialise an export object with the export's argument value
    /// (its own first initialisation entry point).
    fn object_initialise(&mut self, object: u32, value: i32);
    /// Set an export object's short ID (its own second initialisation
    /// entry point).
    fn object_set_short_id(&mut self, object: u32, short_id: u16);
    /// Map an entry key to the value the target attach expects (the
    /// key-mapping lookup).
    fn map_key(&mut self, key: u32) -> u32;
    /// Attach an export object to a target (the target's own attach
    /// entry point).
    fn target_attach(&mut self, target: u32, object: u32, mapped_key: u32);
    /// Whether the global manager is enabled.
    fn manager_enabled(&self) -> bool;
    /// The global manager's flags word.
    fn manager_flags(&self) -> u32;
    /// Notify a sink with a value (the sink's own notification entry
    /// point).
    fn sink_notify(&mut self, sink: u32, value: u32);
}

/// A list of change-export entries.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChangeEntryList {
    /// Entries in list order.
    pub entries: Vec<ChangeEntry>,
}

impl ChangeEntryList {
    /// Export every entry to a destination: for each entry, a new
    /// export object is created, initialised with the given value and
    /// the entry's short ID, attached to the entry's target (through
    /// the key mapping) when it has one, and registered at the
    /// destination under the entry's key and full ID. Afterwards, when
    /// at least one entry was exported, the destination has a sink and
    /// the global manager is enabled, the sink is notified with the
    /// export value unless the manager's flags carry bit 1 without
    /// bit 5. A missing destination exports nothing.
    pub fn export_to(
        &self,
        value: i32,
        dest: Option<&mut dyn ChangeExportDest>,
        host: &mut dyn ChangeExportHost,
    ) {
        let Some(dest) = dest else {
            return;
        };
        let mut changed = false;
        for entry in &self.entries {
            changed = true;
            let object = host.create_object();
            host.object_initialise(object, value);
            host.object_set_short_id(object, entry.id as u16);
            if let Some(target) = entry.target {
                let mapped = host.map_key(entry.key);
                host.target_attach(target, object, mapped);
            }
            dest.register(entry.key, object, entry.id);
        }
        if changed {
            if let Some(sink) = dest.sink() {
                if host.manager_enabled() {
                    let flags = host.manager_flags();
                    if (flags >> 1) & 1 == 0 || (flags >> 5) & 1 == 1 {
                        host.sink_notify(sink, EXPORT_SINK_VALUE);
                    }
                }
            }
        }
    }
}

/// One record of the swapped-pair record list: three stored fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PairRecord {
    /// First stored field.
    pub first: u32,
    /// Second stored field.
    pub second: u32,
    /// Third stored field.
    pub third: u32,
}

/// A list of pair records.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PairRecordList {
    /// Records in list order.
    pub records: Vec<PairRecord>,
}

impl PairRecordList {
    /// Insert a swapped copy of a source record: the new record's
    /// first field takes the source's second field, its second field
    /// takes the source's first field, and its third field is zero;
    /// the new record is appended to the list. A missing source
    /// inserts nothing. Returns the index of the new record.
    pub fn insert_swapped_copy(&mut self, source: Option<&PairRecord>) -> Option<usize> {
        let source = source?;
        self.records.push(PairRecord {
            first: source.second,
            second: source.first,
            third: 0,
        });
        Some(self.records.len() - 1)
    }
}
