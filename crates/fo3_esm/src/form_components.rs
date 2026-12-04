//! Form component families: the small data components that concrete forms
//! carry (name, container contents, AI data, reactions, produce, model
//! texture swaps, destructible data, leveled-list entries and the scalar
//! value/weight/health/quality/damage/clip-rounds components).
//!
//! Each component implements the canon component operations: compare
//! ("differs from another component of the same kind"), copy-from, and
//! where canon has them, save-size, save and post-load reference
//! resolution. A compare or copy whose canon counterpart first casts the
//! other component to its own kind takes `Option<&Self>` here: `None` is
//! the failed cast. Collaborators that do not exist in the port yet
//! (script runtime, extra-data lists, the save/load buffer manager, the
//! model resource loader) are explicit closure/trait seams; the seam
//! call order and conditions are the canon ones.

/// Four-character tag value as canon passes it to the chunk writers:
/// the first character in the most significant byte.
const fn tag4(a: u8, b: u8, c: u8, d: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((c as u32) << 8) | (d as u32)
}

/// Owner information the post-load resolution passes need: the editor
/// name (when it has nonzero length), the form ID and the form type.
pub struct ReferenceOwner<'a> {
    pub editor_name: Option<&'a str>,
    pub form_id: u32,
    pub form_type: u8,
}

// ---------------------------------------------------------------------------
// Scalar components
// ---------------------------------------------------------------------------

/// The uses-count component (a single byte in the component data block).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct UsesForm {
    pub uses: u8,
}

/// The gold-value component.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ValueForm {
    pub value: i32,
}

impl ValueForm {
    /// Copy from another value component; on a successful cast the
    /// owning form is marked modified with change flag 2.
    pub fn copy_from(&mut self, other: Option<&ValueForm>, mark_modified: &mut dyn FnMut(u32)) {
        if let Some(other) = other {
            self.value = other.value;
            mark_modified(2);
        }
    }
}

/// The health component.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct HealthForm {
    pub health: i32,
}

/// The weight component.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct WeightForm {
    pub weight: f32,
}

impl WeightForm {
    /// True when the other component is not a weight component or its
    /// weight differs.
    pub fn differs_from(&self, other: Option<&WeightForm>) -> bool {
        match other {
            None => true,
            Some(other) => self.weight != other.weight,
        }
    }
}

/// The quality component.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct QualityForm {
    pub quality: f32,
}

/// The attack-damage component; the compared value is the form's attack
/// damage accessor result.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct AttackDamageForm {
    pub attack_damage: u16,
}

impl AttackDamageForm {
    pub fn differs_from(&self, other: Option<&AttackDamageForm>) -> bool {
        match other {
            None => true,
            Some(other) => self.attack_damage != other.attack_damage,
        }
    }
}

/// The clip-rounds component.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ClipRoundsForm {
    pub clip_rounds: u8,
}

impl ClipRoundsForm {
    pub fn differs_from(&self, other: Option<&ClipRoundsForm>) -> bool {
        match other {
            None => true,
            Some(other) => self.clip_rounds != other.clip_rounds,
        }
    }
}

/// Which of the sized components a form carries; the input of the
/// component data-size computation.
#[derive(Clone, Copy, Default)]
pub struct ComponentPresence {
    pub uses: bool,
    pub value: bool,
    pub health: bool,
    pub weight: bool,
    pub quality: bool,
    pub attack_damage: bool,
    pub attributes: bool,
    pub clip_rounds: bool,
}

/// Size in bytes of a form's component data block: the uses component
/// assigns 1 (it does not add), value/health/weight/quality add 4 each,
/// attack damage adds 2, the attributes component adds 7 and clip
/// rounds adds 1.
pub fn component_data_size(presence: &ComponentPresence) -> u32 {
    let mut size: u32 = 0;
    if presence.uses {
        size = 1;
    }
    if presence.value {
        size += 4;
    }
    if presence.health {
        size += 4;
    }
    if presence.weight {
        size += 4;
    }
    if presence.quality {
        size += 4;
    }
    if presence.attack_damage {
        size += 2;
    }
    if presence.attributes {
        size += 7;
    }
    if presence.clip_rounds {
        size += 1;
    }
    size
}

// ---------------------------------------------------------------------------
// Full name component
// ---------------------------------------------------------------------------

/// The full-name component.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct FullName {
    pub full_name: String,
}

impl FullName {
    /// True when the other component is not a name component, or when
    /// either name is non-empty and the lengths or the strings differ.
    /// Two empty names never differ.
    pub fn differs_from(&self, other: Option<&FullName>) -> bool {
        let other = match other {
            None => return true,
            Some(other) => other,
        };
        if !self.full_name.is_empty() || !other.full_name.is_empty() {
            if self.full_name.len() != other.full_name.len() {
                return true;
            }
            if self.full_name != other.full_name {
                return true;
            }
        }
        false
    }

    /// Copy the name from another name component (a missing string in
    /// canon copies as the empty string).
    pub fn copy_from(&mut self, other: Option<&FullName>) {
        if let Some(other) = other {
            self.full_name = other.full_name.clone();
        }
    }

    /// Save the name: when it has nonzero length, write it under the
    /// FULL tag with its terminating NUL, length + 1 bytes in total.
    /// The writer is the save-chunk writer seam. Canon passes the
    /// literal value 0x4C4C5546 to the chunk writer here (the
    /// little-endian packing of "FULL"), not the multichar convention
    /// the other component writers use.
    pub fn save(&self, write_chunk: &mut dyn FnMut(u32, &[u8])) {
        if !self.full_name.is_empty() {
            let mut bytes = self.full_name.clone().into_bytes();
            bytes.push(0);
            write_chunk(0x4c4c_5546, &bytes);
        }
    }
}

// ---------------------------------------------------------------------------
// Container component
// ---------------------------------------------------------------------------

/// Opaque copy of a container entry's extra-data list. The extra-data
/// runtime is a seam: `is_empty` is the list's own empty check, which
/// canon consults before deep-copying.
#[derive(Clone, Default)]
pub struct ContainerExtra {
    pub is_empty: bool,
    pub payload: Vec<i32>,
}

/// One container entry: count, form and extra-data list.
#[derive(Clone)]
pub struct ContainerEntry {
    pub count: i32,
    pub form: u32,
    pub extra: Option<ContainerExtra>,
}

impl ContainerEntry {
    /// A fresh entry starts with count 1, no form and no extra list.
    pub fn new() -> Self {
        ContainerEntry {
            count: 1,
            form: 0,
            extra: None,
        }
    }

    /// Copy another entry into this one: the form and count fields,
    /// then, when the source has an extra list that is not empty, a
    /// deep copy of that list.
    pub fn copy_from(&mut self, source: &ContainerEntry) {
        self.form = source.form;
        self.count = source.count;
        if let Some(extra) = &source.extra {
            if !extra.is_empty {
                self.extra = Some(extra.clone());
            }
        }
    }
}

impl Default for ContainerEntry {
    fn default() -> Self {
        Self::new()
    }
}

/// The container component: an ordered entry list, head first.
#[derive(Clone, Default)]
pub struct Container {
    pub entries: Vec<ContainerEntry>,
}

impl Container {
    /// Remove every entry (canon's clear of the container list).
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Copy from another container component: clear this list, then
    /// walk the source list from its head; every entry is copied into a
    /// fresh entry which is added at this list's head (so the copied
    /// list is in reverse source order).
    pub fn copy_from(&mut self, other: Option<&Container>) {
        let source = match other {
            None => return,
            Some(source) => source,
        };
        self.clear();
        for entry in &source.entries {
            let mut copy = ContainerEntry::new();
            copy.copy_from(entry);
            self.entries.insert(0, copy);
        }
    }
}

/// The extra-data list built for one transferred item: the item count
/// it was created with, the item script and its locals when the script
/// branch built it, and the source entry's extra list copied into it.
#[derive(Clone, Default)]
pub struct TransferExtraList {
    pub item_count: u16,
    pub script: Option<u32>,
    pub script_locals: Option<u32>,
    pub copied_extra: Option<ContainerExtra>,
    /// The item form's health value the extra copy was made with.
    pub health: f32,
}

impl TransferExtraList {
    pub fn new(item_count: u16) -> Self {
        TransferExtraList {
            item_count,
            script: None,
            script_locals: None,
            copied_extra: None,
            health: 0.0,
        }
    }

    /// Copy a source extra list into this one (the health value is the
    /// item form's current health, as canon passes it).
    pub fn copy_extra_from(&mut self, extra: &ContainerExtra, health: f32) {
        self.copied_extra = Some(extra.clone());
        self.health = health;
    }
}

/// Host services for transferring a container's whole contents to a
/// target reference. All methods are seams onto the actor, script and
/// message runtimes; the transfer algorithm itself is canon.
pub trait ContainerTransferHost {
    /// The target cast to an actor, when it is one.
    fn target_as_actor(&self) -> Option<u32>;
    /// Whether that actor is the player.
    fn actor_is_player(&self, actor: u32) -> bool;
    /// The script attached to a form, as an opaque token.
    fn script_of(&self, form: u32) -> Option<u32>;
    /// A script's locals block, as an opaque token.
    fn script_locals_of(&self, script: u32) -> u32;
    /// Run a script once on a freshly created temporary reference
    /// carrying the given extra list (the reference is destroyed by
    /// the host afterwards, as canon destroys it).
    fn run_script_on_new_reference(&mut self, script: u32, extra: &TransferExtraList);
    /// The health value used when copying an item's extra list.
    fn health_of(&self, form: u32) -> f32;
    /// Add an item to the target (actor or plain reference).
    fn add_item(&mut self, form: u32, extra: Option<TransferExtraList>, count: i32);
    /// A form's full name, for the receipt message.
    fn full_name_of(&self, form: u32) -> String;
    /// A form's type byte, for the receipt message icon selection.
    fn form_type_of(&self, form: u32) -> u8;
    /// The pickup sound for a form (second argument 1, third 0 in
    /// canon); 0 when there is none.
    fn pickup_sound(&mut self, form: u32) -> u32;
    /// The two global receipt-message strings, in canon order.
    fn receipt_strings(&self) -> (String, String);
    /// Show the receipt message with the gift-box icon for 2 seconds.
    fn show_receipt_message(&mut self, text: &str, sound: u32);
}

impl Container {
    /// Transfer every entry to the target reference.
    ///
    /// Per entry: a scripted item is added one copy at a time, each
    /// copy running its script once on a temporary reference with a
    /// fresh extra list holding the script and its locals; an
    /// unscripted item is added in one call with its full count and,
    /// when it has an extra list, a copy of that list. Afterwards,
    /// when the target is the player, at least one item was moved and
    /// the transfer was not silent, a receipt message naming the last
    /// item is shown for the item types canon lists.
    pub fn transfer_all_items(&self, host: &mut dyn ContainerTransferHost, silent: bool) {
        let actor = host.target_as_actor();
        let mut last: Option<&ContainerEntry> = None;
        for item in &self.entries {
            last = Some(item);
            let script = host.script_of(item.form);
            match script {
                Some(script) => {
                    for _ in 0..item.count {
                        let mut extra_list = TransferExtraList::new(1);
                        // A freshly created list never reports the
                        // "has no script block" state canon checks, so
                        // the script block is always attached.
                        extra_list.script = Some(script);
                        extra_list.script_locals = Some(host.script_locals_of(script));
                        host.run_script_on_new_reference(script, &extra_list);
                        if let Some(extra) = &item.extra {
                            let health = host.health_of(item.form);
                            extra_list.copy_extra_from(extra, health);
                        }
                        host.add_item(item.form, Some(extra_list), 1);
                    }
                }
                None => {
                    let extra_list = match &item.extra {
                        Some(extra) => {
                            let mut list = TransferExtraList::new(item.count as u16);
                            let health = host.health_of(item.form);
                            list.copy_extra_from(extra, health);
                            Some(list)
                        }
                        None => None,
                    };
                    host.add_item(item.form, extra_list, item.count);
                }
            }
        }
        if let (Some(actor), Some(last)) = (actor, last) {
            if host.actor_is_player(actor) && !silent {
                let name = host.full_name_of(last.form);
                let (first_string, second_string) = host.receipt_strings();
                let text = if last.count > 1 {
                    format!("{} {}{} {}", last.count, name, first_string, second_string)
                } else {
                    format!("{} {}", name, second_string)
                };
                match host.form_type_of(last.form) {
                    0x18 | 0x19 | 0x1e | 0x1f | 0x28 | 0x29 | 0x2e | 0x2f | 0x32 => {
                        let sound = host.pickup_sound(last.form);
                        host.show_receipt_message(&text, sound);
                    }
                    _ => {}
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Produce component
// ---------------------------------------------------------------------------

/// Per-season harvest chance, one byte per season in canon order.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct SeasonChance {
    pub spring: u8,
    pub summer: u8,
    pub fall: u8,
    pub winter: u8,
}

/// The produce component: the form produced on harvest and the
/// per-season chances. `produce` is an opaque form token (0 = none).
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ProduceForm {
    pub produce: u32,
    pub chance: SeasonChance,
}

impl ProduceForm {
    /// Set the chances from a source block, when one is given.
    pub fn set_chance(&mut self, source: Option<&SeasonChance>) {
        if let Some(source) = source {
            self.chance = *source;
        }
    }

    pub fn copy_from(&mut self, other: Option<&ProduceForm>) {
        if let Some(other) = other {
            self.produce = other.produce;
            self.set_chance(Some(&other.chance));
        }
    }

    /// True when the other component is not a produce component, the
    /// produced forms differ, or the four chance bytes differ.
    pub fn differs_from(&self, other: Option<&ProduceForm>) -> bool {
        match other {
            None => true,
            Some(other) => self.produce != other.produce || self.chance != other.chance,
        }
    }
}

// ---------------------------------------------------------------------------
// Reaction component
// ---------------------------------------------------------------------------

/// One faction reaction: the faction (a form ID before resolution, the
/// resolved form token afterwards), the reaction modifier and the
/// group-combat-reaction value.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Reaction {
    pub faction: u32,
    pub modifier: i32,
    pub group_reaction: i32,
}

/// The reaction component: an ordered reaction list, head first.
#[derive(Clone, Default)]
pub struct ReactionForm {
    pub reactions: Vec<Reaction>,
}

impl ReactionForm {
    /// True when the other component is not a reaction component, or
    /// the lists differ entry by entry in faction, modifier or group
    /// reaction, or either list has entries the other lacks. A
    /// trailing empty node on the other list does not count.
    pub fn differs_from(&self, other: Option<&ReactionForm>) -> bool {
        let other = match other {
            None => return true,
            Some(other) => other,
        };
        let mut index = 0;
        loop {
            let mine = self.reactions.get(index);
            let theirs = other.reactions.get(index);
            match (mine, theirs) {
                (None, None) => return false,
                (None, Some(_)) => return true,
                (Some(_), None) => return true,
                (Some(a), Some(b)) => {
                    if a.faction != b.faction
                        || a.modifier != b.modifier
                        || a.group_reaction != b.group_reaction
                    {
                        return true;
                    }
                }
            }
            index += 1;
        }
    }

    /// The save size of this component under the given change flags.
    /// Only flag bit 2 contributes: 6 bytes when the save buffer is in
    /// chunked mode, plus 2, plus 8 per reaction. When save-size
    /// logging is enabled and a current-form record is supplied, the
    /// canon log line is pushed to `log`.
    pub fn save_size(
        &self,
        flags: u32,
        chunked: bool,
        log: Option<(&str, u32, u32)>,
        diagnostics: &mut Vec<String>,
    ) -> u16 {
        let mut size: u16 = 0;
        if flags & 4 != 0 {
            if chunked {
                size = 6;
            }
            size += 2;
            size += (self.reactions.len() as u16) * 8;
            if let Some((form_name, form_id, form_flags)) = log {
                diagnostics.push(format!(
                    "GetSaveSize(): {:<5} for form {:08X} {} with flags {:08X} ending at line {} in file {}",
                    size,
                    form_id,
                    form_name,
                    form_flags,
                    0x557,
                    "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\TESReactionForm.cpp"
                ));
            }
        }
        size
    }

    /// Remove every reaction (canon's clear of the reaction list).
    pub fn clear(&mut self) {
        self.reactions.clear();
    }

    /// Set one faction's reaction: a zero faction does nothing. An
    /// existing entry with a zero new value and a zero group-reaction
    /// field is removed; an existing entry otherwise takes the new
    /// value; a missing faction is appended only for a nonzero value.
    pub fn set_reaction(&mut self, faction: u32, value: i32) {
        if faction == 0 {
            return;
        }
        for index in 0..self.reactions.len() {
            if self.reactions[index].faction == faction {
                if value == 0 && self.reactions[index].group_reaction == 0 {
                    self.reactions.remove(index);
                } else {
                    self.reactions[index].modifier = value;
                }
                return;
            }
        }
        if value != 0 {
            self.reactions.push(Reaction {
                faction,
                modifier: value,
                group_reaction: 0,
            });
        }
    }

    /// Post-load resolution: rewrite every reaction's faction from its
    /// stored form ID through the owner's file. Entries whose faction
    /// form cannot be found are removed and reported. `resolve_id`
    /// applies the file-relative ID fixup, `lookup` maps an ID to its
    /// resolved form token.
    pub fn resolve_references(
        &mut self,
        owner: &ReferenceOwner,
        resolve_id: &dyn Fn(u32) -> u32,
        lookup: &dyn Fn(u32) -> Option<u32>,
        diagnostics: &mut Vec<String>,
    ) {
        let mut index = 0;
        while index < self.reactions.len() {
            let form_id = resolve_id(self.reactions[index].faction);
            match lookup(form_id) {
                Some(form) => {
                    self.reactions[index].faction = form;
                    index += 1;
                }
                None => {
                    diagnostics.push(format!(
                        "MASTERFILE: Form ({:08X}) not found for reaction of pForm ({:08X}) '{}'.\r\n",
                        form_id, owner.form_id, owner.editor_name.unwrap_or("")
                    ));
                    self.reactions.remove(index);
                }
            }
        }
    }
}

/// The record the save/load manager reports for the form currently
/// being loaded.
#[derive(Clone, Copy)]
pub struct SaveFormInfo {
    pub form_id: u32,
    pub version: u8,
    pub flags: u32,
}

/// The save/load buffer seam for the reaction load: chunked-mode
/// query, raw reads, the form-ID read (which applies the load fixup),
/// the buffer position and the current-form record.
pub trait ReactionLoadStream {
    fn is_chunked(&self) -> bool;
    fn read_u32(&mut self) -> u32;
    fn read_u16(&mut self) -> u16;
    fn read_form_id(&mut self) -> u32;
    fn position(&self) -> u32;
    fn version(&self) -> u8;
    fn current_form_info(&self) -> Option<SaveFormInfo>;
}

impl ReactionForm {
    /// Load the reaction block for the given change flags. Nothing is
    /// read unless flag bit 2 is set. In chunked mode a block marker
    /// is read first and checked, then the block length; the list is
    /// cleared and rebuilt from (form ID, reaction) pairs; in chunked
    /// mode the consumed length is finally checked against the block
    /// length and any overrun or underrun is reported.
    pub fn load(
        &mut self,
        change_flags: u32,
        stream: &mut dyn ReactionLoadStream,
        editor_id_of: &dyn Fn(u32) -> String,
        diagnostics: &mut Vec<String>,
    ) {
        const SOURCE_FILE: &str =
            "c:\\_Fallout3\\Platforms\\Common\\Code\\Fallout Shared\\TESReactionForm.cpp";
        if change_flags & 4 != 0 {
            let mut length: u16 = 0;
            let mut start: u32 = 0;
            if stream.is_chunked() {
                let marker = stream.read_u32();
                if marker != 0x424c_4f4b {
                    match stream.current_form_info() {
                        Some(info) => diagnostics.push(format!(
                            "SAVELOAD: (LoadGame Buffer error) Block Header is incorrect in file {} on line {}.  Currently loading form is {:08X} {} with version {} and flags {:08X}",
                            SOURCE_FILE,
                            1415,
                            info.form_id,
                            editor_id_of(info.form_id),
                            info.version,
                            info.flags
                        )),
                        None => diagnostics.push(format!(
                            "SAVELOAD: (LoadGame Buffer error) Block Header is incorrect in file {} on line {}.  Current version is {}",
                            SOURCE_FILE,
                            1415,
                            stream.version()
                        )),
                    }
                }
                start = stream.position();
                length = stream.read_u16();
            }
            self.clear();
            let count = stream.read_u16();
            for _ in 0..count {
                let form_id = stream.read_form_id();
                let reaction = stream.read_u32() as i32;
                self.set_reaction(form_id, reaction);
            }
            if stream.is_chunked() {
                let end = stream.position();
                let expected = length as u32 + start;
                match stream.current_form_info() {
                    Some(info) => {
                        if end > expected {
                            diagnostics.push(format!(
                                "SAVELOAD: LoadGame Buffer overrun of {} bytes in file {} on line {}.  Currently loading form is {:08X} {} with version {} and flags {:08X}",
                                end - expected,
                                SOURCE_FILE,
                                1433,
                                info.form_id,
                                editor_id_of(info.form_id),
                                info.version,
                                info.flags
                            ));
                        } else if end < expected {
                            diagnostics.push(format!(
                                "SAVELOAD: LoadGame Buffer underrun of {} bytes in file {} on line {}.  Currently loading form is {:08X} {} with version {} and flags {:08X}",
                                expected - end,
                                SOURCE_FILE,
                                1433,
                                info.form_id,
                                editor_id_of(info.form_id),
                                info.version,
                                info.flags
                            ));
                        }
                    }
                    None => {
                        if end > expected {
                            diagnostics.push(format!(
                                "SAVELOAD: LoadGame Buffer overrun of {} bytes in file {} on line {}.  Current version is {}",
                                end - expected,
                                SOURCE_FILE,
                                1433,
                                stream.version()
                            ));
                        } else if end < expected {
                            diagnostics.push(format!(
                                "SAVELOAD: LoadGame Buffer underrun of {} bytes in file {} on line {}.  Current version is {}",
                                expected - end,
                                SOURCE_FILE,
                                1433,
                                stream.version()
                            ));
                        }
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// AI component
// ---------------------------------------------------------------------------

/// The AI component of an actor base. The package list compare and
/// copy are seams onto the AI package list runtime.
#[derive(Clone, Default)]
pub struct AiForm {
    pub aggression: u8,
    pub confidence: u8,
    pub energy: u8,
    pub responsibility: u8,
    pub mood: u8,
    pub services: i32,
    pub teaches: u8,
    pub max_training_level: u8,
    pub assistance: u8,
    pub aggro_radius_behavior: u8,
    pub aggro_radius: i32,
    /// AI package form tokens, in list order.
    pub ai_packages: Vec<u32>,
}

impl AiForm {
    /// True when the other component is not an AI component, or any
    /// scalar field differs (in canon's check order), or the package
    /// lists differ per the package-list seam.
    pub fn differs_from(
        &self,
        other: Option<&AiForm>,
        package_lists_differ: &dyn Fn(&[u32], &[u32]) -> bool,
    ) -> bool {
        let other = match other {
            None => return true,
            Some(other) => other,
        };
        if self.aggression != other.aggression {
            return true;
        }
        if self.assistance != other.assistance {
            return true;
        }
        if self.confidence != other.confidence {
            return true;
        }
        if self.energy != other.energy {
            return true;
        }
        if self.responsibility != other.responsibility {
            return true;
        }
        if self.mood != other.mood {
            return true;
        }
        if self.aggro_radius != other.aggro_radius {
            return true;
        }
        if self.aggro_radius_behavior != other.aggro_radius_behavior {
            return true;
        }
        if self.services != other.services {
            return true;
        }
        if self.teaches as i32 + 32 != other.teaches as i32 + 32 {
            return true;
        }
        if self.max_training_level != other.max_training_level {
            return true;
        }
        package_lists_differ(&self.ai_packages, &other.ai_packages)
    }

    /// Set the confidence; when asked to mark modified, the owning
    /// actor base is marked with change flag 8.
    pub fn set_confidence(
        &mut self,
        confidence: u8,
        mark_modified: bool,
        mark: &mut dyn FnMut(u32),
    ) {
        self.confidence = confidence;
        if mark_modified {
            mark(8);
        }
    }

    /// Copy the scalar fields from another AI component, notifying
    /// the owner (change flag 8) after every field, in canon's order:
    /// mood is copied only when the source value is below 8
    /// (and then notified inside the guard), and the teaches value is
    /// copied only when it is at most 13, with the notification made
    /// either way.
    pub fn copy_fields(&mut self, source: &AiForm, notify: &mut dyn FnMut(u32)) {
        self.aggression = source.aggression;
        notify(8);
        self.assistance = source.assistance;
        notify(8);
        self.confidence = source.confidence;
        notify(8);
        self.energy = source.energy;
        notify(8);
        self.responsibility = source.responsibility;
        notify(8);
        if source.mood < 8 {
            self.mood = source.mood;
            notify(8);
        }
        self.aggro_radius_behavior = source.aggro_radius_behavior;
        notify(8);
        self.aggro_radius = source.aggro_radius;
        notify(8);
        self.services = source.services;
        notify(8);
        if source.teaches <= 13 {
            self.teaches = source.teaches;
        }
        notify(8);
        self.max_training_level = source.max_training_level;
        notify(8);
    }

    /// Copy from another AI component: the scalar fields, then the
    /// package list through its seam.
    pub fn copy_from(
        &mut self,
        other: Option<&AiForm>,
        notify: &mut dyn FnMut(u32),
        copy_package_list: &mut dyn FnMut(&mut Vec<u32>, &[u32]),
    ) {
        if let Some(other) = other {
            self.copy_fields(other, notify);
            copy_package_list(&mut self.ai_packages, &other.ai_packages);
        }
    }
}

// ---------------------------------------------------------------------------
// Model and model texture-swap components
// ---------------------------------------------------------------------------

/// The model component: a model path plus the single model field the
/// copy operation carries over.
#[derive(Clone, Default)]
pub struct Model {
    pub model_path: Option<String>,
    pub model_field: i32,
}

impl Model {
    /// The canon model compare: a missing other model differs; when
    /// both paths exist they compare case-insensitively; a present
    /// path against a missing one differs only when it is non-empty.
    pub fn differs_from(&self, other: Option<&Model>) -> bool {
        let other = match other {
            None => return true,
            Some(other) => other,
        };
        match (&self.model_path, &other.model_path) {
            (Some(mine), Some(theirs)) => !mine.eq_ignore_ascii_case(theirs),
            (Some(mine), None) => !mine.is_empty(),
            (None, Some(theirs)) => !theirs.is_empty(),
            (None, None) => false,
        }
    }

    /// Copy the model field from another model component, when the
    /// source casts to one.
    pub fn copy_from(&mut self, other: Option<&Model>) {
        if let Some(other) = other {
            self.model_field = other.model_field;
        }
    }
}

/// One texture-swap entry: the replacement texture token, the 3D
/// index it applies to and its name (a 128-byte field in canon,
/// compared as a C string).
#[derive(Clone, Default)]
pub struct TextureSwap {
    pub texture_id: i32,
    pub index_3d: i32,
    pub name: String,
}

/// The model texture-swap component.
#[derive(Clone, Default)]
pub struct ModelTextureSwap {
    pub model: Model,
    pub textures: Vec<TextureSwap>,
}

impl ModelTextureSwap {
    /// Find the swap entry for a 3D index; index -1 never matches.
    pub fn find_texture(&self, index_3d: i32) -> Option<&TextureSwap> {
        if index_3d == -1 {
            return None;
        }
        self.textures.iter().find(|entry| entry.index_3d == index_3d)
    }

    /// Add or update a swap entry: nothing happens for a zero
    /// texture. (Canon also returns early for a null name pointer;
    /// the port's name is a string slice, which cannot be null, and
    /// an empty name is added like any other.) An entry for the index
    /// is created (name and index set, appended) when none exists;
    /// its texture is then set.
    pub fn add_texture(&mut self, name: &str, index_3d: i32, texture_id: i32) {
        if texture_id == 0 {
            return;
        }
        let position = match self.textures.iter().position(|e| e.index_3d == index_3d) {
            Some(position) => position,
            None => {
                self.textures.push(TextureSwap {
                    texture_id: 0,
                    index_3d,
                    name: name.to_string(),
                });
                self.textures.len() - 1
            }
        };
        self.textures[position].texture_id = texture_id;
    }

    /// Remove every swap entry.
    pub fn clear_textures(&mut self) {
        self.textures.clear();
    }

    /// True when the model parts differ, the other component is not a
    /// texture swap, the entry counts differ, or any of the other
    /// component's entries has no match here with the same texture and
    /// (when both names are non-empty) a case-insensitively equal name.
    pub fn differs_from(
        &self,
        other_model: Option<&Model>,
        other: Option<&ModelTextureSwap>,
    ) -> bool {
        if self.model.differs_from(other_model) {
            return true;
        }
        let other = match other {
            None => return true,
            Some(other) => other,
        };
        if other.textures.len() != self.textures.len() {
            return true;
        }
        for entry in &other.textures {
            let matched = self.find_texture(entry.index_3d);
            match matched {
                None => return true,
                Some(matched) => {
                    if matched.texture_id != entry.texture_id {
                        return true;
                    }
                    if !matched.name.is_empty()
                        && !entry.name.is_empty()
                        && !matched.name.eq_ignore_ascii_case(&entry.name)
                    {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Copy from another component: the model field first, then, when
    /// the source is a texture swap, clear this list and re-add every
    /// source entry through the add operation.
    pub fn copy_from(&mut self, source_model: Option<&Model>, source: Option<&ModelTextureSwap>) {
        self.model.copy_from(source_model);
        if let Some(source) = source {
            self.clear_textures();
            for entry in &source.textures {
                self.add_texture(&entry.name, entry.index_3d, entry.texture_id);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Destructible object component
// ---------------------------------------------------------------------------

/// The per-stage model component token used by the resource-load seam.
pub type ModelToken = u32;

/// Extra data attached to a destruction stage; compared through its
/// payload (canon calls the extra object's own differs operation).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct DestructionExtra {
    pub payload: Vec<i32>,
}

/// One destruction stage.
#[derive(Clone, Default)]
pub struct DestructionStage {
    pub health_percent: u8,
    pub index: u8,
    pub damage_stage: u8,
    pub flags: u32,
    pub self_damage: u32,
    /// Explosion form token (0 = none).
    pub explosion: u32,
    /// Debris form token (0 = none).
    pub debris: u32,
    pub debris_count: u32,
    /// The stage's own model token (0 = none).
    pub model: ModelToken,
    /// The replacement model token (0 = none).
    pub replacement_model: ModelToken,
    pub extra: Option<DestructionExtra>,
}

/// The destructible data block: health, flags and the stage list.
#[derive(Clone, Default)]
pub struct DestructionData {
    pub health: u32,
    pub flags: u8,
    /// Value canon caches for the two bound-object form types.
    pub bound_value: i32,
    pub stages: Vec<DestructionStage>,
}

/// The destructible object component.
#[derive(Clone, Default)]
pub struct DestructibleObjectForm {
    pub data: Option<DestructionData>,
}

impl DestructibleObjectForm {
    /// Queue the stage models for loading: for every stage, its own
    /// model through the model loader (with the bound object's type
    /// code and the fixed true/false/false flags), then the
    /// explosion's and the debris' model components through the
    /// resource queue. Priorities and the queued-file token are opaque
    /// seam values.
    pub fn queue_resource_loads(
        &self,
        object_type_code: i32,
        priority: i32,
        file: u32,
        load_model: &mut dyn FnMut(ModelToken, i32, u32, i32, bool, bool, bool),
        queue_form_model: &mut dyn FnMut(u32, i32, u32),
    ) {
        let data = match &self.data {
            None => return,
            Some(data) => data,
        };
        for stage in &data.stages {
            if stage.model != 0 {
                load_model(
                    stage.model,
                    priority,
                    file,
                    object_type_code,
                    true,
                    false,
                    false,
                );
            }
            if stage.explosion != 0 {
                queue_form_model(stage.explosion, priority, file);
            }
            if stage.debris != 0 {
                queue_form_model(stage.debris, priority, file);
            }
        }
    }

    /// True when the other component is not a destructible component,
    /// exactly one side has data, or health, flags or stage count
    /// differ, or any stage differs in index, flags, health percent,
    /// damage stage, self damage or explosion, or exactly one stage
    /// has extra data, or both stages' extra data differs. (Canon
    /// compares the other side's debris against itself, so debris
    /// never makes two stages differ.)
    pub fn differs_from(&self, other: Option<&DestructibleObjectForm>) -> bool {
        let other = match other {
            None => return true,
            Some(other) => other,
        };
        let rhs = other.data.as_ref();
        let lhs = self.data.as_ref();
        match (lhs, rhs) {
            (None, None) => return false,
            (None, Some(_)) | (Some(_), None) => return true,
            _ => {}
        }
        let lhs = lhs.unwrap();
        let rhs = rhs.unwrap();
        if lhs.health != rhs.health {
            return true;
        }
        if lhs.flags != rhs.flags {
            return true;
        }
        if lhs.stages.len() != rhs.stages.len() {
            return true;
        }
        for (a, b) in lhs.stages.iter().zip(rhs.stages.iter()) {
            if a.index != b.index {
                return true;
            }
            if a.flags != b.flags {
                return true;
            }
            if a.health_percent != b.health_percent {
                return true;
            }
            if a.damage_stage != b.damage_stage {
                return true;
            }
            if a.self_damage != b.self_damage {
                return true;
            }
            if a.explosion != b.explosion {
                return true;
            }
            match (&a.extra, &b.extra) {
                (Some(_), None) | (None, Some(_)) => return true,
                (Some(ea), Some(eb)) => {
                    if ea != eb {
                        return true;
                    }
                }
                (None, None) => {}
            }
        }
        false
    }

    /// Post-load resolution: rewrite every stage's explosion and
    /// debris from their stored form IDs (typed lookups; a failed
    /// lookup clears the reference and is reported with the canon
    /// message for the owner's name state), resolve each stage model
    /// through its seam, and for the two bound-object form types
    /// (0x2a, 0x2b) cache the owner's bound value.
    pub fn resolve_references(
        &mut self,
        owner: &ReferenceOwner,
        resolve_id: &dyn Fn(u32) -> u32,
        lookup_explosion: &dyn Fn(u32) -> Option<u32>,
        lookup_debris: &dyn Fn(u32) -> Option<u32>,
        resolve_model: &mut dyn FnMut(ModelToken),
        bound_value_of: &dyn Fn() -> i32,
        diagnostics: &mut Vec<String>,
    ) {
        let data = match &mut self.data {
            None => return,
            Some(data) => data,
        };
        for (i, stage) in data.stages.iter_mut().enumerate() {
            if stage.explosion != 0 {
                let id = resolve_id(stage.explosion);
                match lookup_explosion(id) {
                    Some(form) => stage.explosion = form,
                    None => {
                        stage.explosion = 0;
                        match owner.editor_name {
                            Some(name) => diagnostics.push(format!(
                                "MASTERFILE: Unable to find stage {} explosion ({:08X}) on owner object \"{}\".",
                                i, id, name
                            )),
                            None => diagnostics.push(format!(
                                "MASTERFILE: Unable to find stage {} explosion ({:08X}) on owner object ({:08X}).",
                                i, id, owner.form_id
                            )),
                        }
                    }
                }
            }
            if stage.debris != 0 {
                let id = resolve_id(stage.debris);
                match lookup_debris(id) {
                    Some(form) => stage.debris = form,
                    None => {
                        stage.debris = 0;
                        match owner.editor_name {
                            Some(name) => diagnostics.push(format!(
                                "MASTERFILE: Unable to find stage {} debris ({:08X}) on owner object \"{}\".",
                                i, id, name
                            )),
                            None => diagnostics.push(format!(
                                "MASTERFILE: Unable to find stage {} debris ({:08X}) on owner object ({:08X}).",
                                i, id, owner.form_id
                            )),
                        }
                    }
                }
            }
            if stage.model != 0 {
                resolve_model(stage.model);
            }
        }
        match owner.form_type {
            0x2a | 0x2b => {
                data.bound_value = bound_value_of();
            }
            _ => {}
        }
    }

    /// Save the destructible block (the restart-save writer): the
    /// header record under the TSED tag, then per stage the stage
    /// record under DTSD, the replacement model's own save when it
    /// has one, and the FTSD end tag. When `swap_bytes` is set the
    /// header health and the stage integer fields are written
    /// byte-swapped. The writer operations are the save-chunk seams.
    pub fn save(
        &self,
        swap_bytes: bool,
        write_chunk: &mut dyn FnMut(u32, &[u8]),
        save_model: &mut dyn FnMut(ModelToken, u32, u32, u32),
        write_end_tag: &mut dyn FnMut(u32),
    ) {
        let data = match &self.data {
            None => return,
            Some(data) => data,
        };
        let mut header = Vec::with_capacity(8);
        let health = if swap_bytes {
            data.health.swap_bytes()
        } else {
            data.health
        };
        header.extend_from_slice(&health.to_le_bytes());
        header.push(data.stages.len() as u8);
        header.push(data.flags);
        header.extend_from_slice(&[0, 0]);
        write_chunk(tag4(b'T', b'S', b'E', b'D'), &header);
        for (i, stage) in data.stages.iter().enumerate() {
            let mut record = Vec::with_capacity(20);
            let packed = (stage.index as u32)
                | ((i as u32) << 8)
                | ((stage.health_percent as u32) << 16)
                | ((stage.damage_stage as u32) << 24);
            record.extend_from_slice(&packed.to_le_bytes());
            let fields = [
                stage.self_damage,
                stage.explosion,
                stage.debris,
                stage.debris_count,
            ];
            for field in fields {
                let value = if swap_bytes {
                    field.swap_bytes()
                } else {
                    field
                };
                record.extend_from_slice(&value.to_le_bytes());
            }
            write_chunk(tag4(b'D', b'T', b'S', b'D'), &record);
            if stage.replacement_model != 0 {
                save_model(
                    stage.replacement_model,
                    tag4(b'L', b'D', b'M', b'D'),
                    tag4(b'T', b'D', b'M', b'D'),
                    tag4(b'S', b'D', b'M', b'D'),
                );
            }
            write_end_tag(tag4(b'F', b'T', b'S', b'D'));
        }
    }
}

// ---------------------------------------------------------------------------
// Leveled list component
// ---------------------------------------------------------------------------

/// Extra data attached to a leveled entry; deep-copied on the list
/// copy when present and not empty.
#[derive(Clone, Default)]
pub struct LeveledExtra {
    pub is_empty: bool,
    pub payload: Vec<i32>,
}

/// One leveled-list entry: the form (a form ID before resolution, the
/// resolved form token afterwards), level and count.
#[derive(Clone)]
pub struct LeveledEntry {
    pub form: u32,
    pub level: i16,
    pub count: i16,
    pub extra: Option<LeveledExtra>,
}

impl LeveledEntry {
    /// A fresh entry starts with no form, no extra list, count 1 and
    /// level 1.
    pub fn new() -> Self {
        LeveledEntry {
            form: 0,
            level: 1,
            count: 1,
            extra: None,
        }
    }

    /// Clone another entry: form, level and count, then a deep copy
    /// of its extra list when it has one that is not empty.
    pub fn cloned_from(source: &LeveledEntry) -> Self {
        let mut entry = LeveledEntry {
            form: source.form,
            level: source.level,
            count: source.count,
            extra: None,
        };
        if let Some(extra) = &source.extra {
            if !extra.is_empty {
                entry.extra = Some(extra.clone());
            }
        }
        entry
    }
}

impl Default for LeveledEntry {
    fn default() -> Self {
        Self::new()
    }
}

/// The leveled-list component shared by the leveled item, creature
/// and actor lists.
#[derive(Clone, Default)]
pub struct LeveledList {
    pub entries: Vec<LeveledEntry>,
    pub chance_none: u8,
    pub flags: u8,
    /// The chance-none global form token (0 = none).
    pub chance_global: u32,
}

impl LeveledList {
    fn set_flag(&mut self, bit: u8, on: bool) {
        if on {
            self.flags |= bit;
        } else {
            self.flags &= !bit;
        }
    }

    /// Remove every entry (canon's clear of the leveled list).
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Copy from another leveled list component: clear this list,
    /// append a clone of every source entry in source order, then
    /// take over the chance global, the chance-none value, and flags
    /// bit 0, the use-all bit (bit 1, from the source's own use-all
    /// query, supplied by the caller) and bit 2.
    pub fn copy_from(&mut self, other: Option<&LeveledList>, source_use_all: bool) {
        let source = match other {
            None => return,
            Some(source) => source,
        };
        self.clear();
        for entry in &source.entries {
            self.entries.push(LeveledEntry::cloned_from(entry));
        }
        self.chance_global = source.chance_global;
        self.chance_none = source.chance_none;
        self.set_flag(1, source.flags & 1 != 0);
        self.set_flag(2, source_use_all);
        self.set_flag(4, source.flags & 4 != 0);
    }

    /// Post-load resolution: rewrite every entry's form from its
    /// stored form ID through the owner's file; entries whose form
    /// cannot be found are removed (with their extra lists) and
    /// reported, surviving entries resolve their extra data through
    /// its seam. The chance global is then resolved through the typed
    /// global lookup and reported the same way when missing. The
    /// owner may be absent, in which case the unknown-owner messages
    /// are used and no file fixup context exists.
    pub fn resolve_references(
        &mut self,
        owner: Option<&ReferenceOwner>,
        resolve_id: &dyn Fn(u32) -> u32,
        lookup: &dyn Fn(u32) -> Option<u32>,
        lookup_global: &dyn Fn(u32) -> Option<u32>,
        resolve_extra: &mut dyn FnMut(&mut LeveledExtra),
        diagnostics: &mut Vec<String>,
    ) {
        let mut index = 0;
        while index < self.entries.len() {
            let id = resolve_id(self.entries[index].form);
            match lookup(id) {
                Some(form) => {
                    self.entries[index].form = form;
                    if let Some(extra) = &mut self.entries[index].extra {
                        resolve_extra(extra);
                    }
                    index += 1;
                }
                None => {
                    self.entries.remove(index);
                    match owner {
                        Some(owner) => match owner.editor_name {
                            Some(name) => diagnostics.push(format!(
                                "MASTERFILE: Unable to find Leveled Object Form ({:08X}) for owner object \"{}\".",
                                id, name
                            )),
                            None => diagnostics.push(format!(
                                "MASTERFILE: Unable to find Leveled Object Form ({:08X}) for owner object ({:08X}).",
                                id, owner.form_id
                            )),
                        },
                        None => diagnostics.push(format!(
                            "MASTERFILE: Unable to find Leveled Object Form ({:08X}) for unknown owner.",
                            id
                        )),
                    }
                }
            }
        }
        if self.chance_global != 0 {
            let id = resolve_id(self.chance_global);
            match lookup_global(id) {
                Some(form) => self.chance_global = form,
                None => {
                    self.chance_global = 0;
                    match owner {
                        Some(owner) => match owner.editor_name {
                            Some(name) => diagnostics.push(format!(
                                "MASTERFILE: Unable to find Leveled Chance Global ({:08X}) for owner object \"{}\".",
                                id, name
                            )),
                            None => diagnostics.push(format!(
                                "MASTERFILE: Unable to find Leveled Chance Global ({:08X}) for owner object ({:08X}).",
                                id, owner.form_id
                            )),
                        },
                        None => diagnostics.push(format!(
                            "MASTERFILE: Unable to find Leveled Chance Global ({:08X}) for unknown owner.",
                            id
                        )),
                    }
                }
            }
        }
    }
}
