//! Biped model component: the per-sex model, icon and sound parts carried
//! by biped forms (characters, creatures, armour, weapons) — two biped
//! models, two world models, two icons, two message icons and one sound
//! part arranged around an eight-byte data block — together with their
//! copy, comparison, save, flag and model-access behaviour, and the
//! animation group name list component with its comparison.
//!
//! The component is plain data. Everything that belongs to the save
//! stream, the model resource machinery or the global registries is
//! reached through the small host traits and closures below, so the
//! element-level behaviour of the original component is preserved
//! without depending on those subsystems being ported first.

/// Chunk tag of the component's eight-byte data block when saved.
const TAG_DATA_BLOCK: u32 = 0x5444_4D42;
/// Chunk tags of the first biped model's save (main, texture, alternate).
const TAG_BIPED_MODEL_FIRST: (u32, u32, u32) = (0x4C44_4F4D, 0x5444_4F4D, 0x5344_4F4D);
/// Chunk tag of the first biped model's texture save.
const TAG_BIPED_MODEL_TEXTURES_FIRST: u32 = 0x4444_4F4D;
/// Chunk tags of the first world model's save (main, texture, alternate).
const TAG_WORLD_MODEL_FIRST: (u32, u32, u32) = (0x3244_4F4D, 0x5432_4F4D, 0x5332_4F4D);
/// Chunk tag of the first icon's save.
const TAG_ICON_FIRST: u32 = 0x4E4F_4349;
/// Chunk tag of the first message icon's save.
const TAG_MESSAGE_ICON_FIRST: u32 = 0x4F43_494D;
/// Chunk tags of the second biped model's save (main, texture, alternate).
const TAG_BIPED_MODEL_SECOND: (u32, u32, u32) = (0x3344_4F4D, 0x5433_4F4D, 0x5333_4F4D);
/// Chunk tag of the second biped model's texture save.
const TAG_BIPED_MODEL_TEXTURES_SECOND: u32 = 0x4453_4F4D;
/// Chunk tags of the second world model's save (main, texture, alternate).
const TAG_WORLD_MODEL_SECOND: (u32, u32, u32) = (0x3444_4F4D, 0x5434_4F4D, 0x5334_4F4D);
/// Chunk tag of the second icon's save.
const TAG_ICON_SECOND: u32 = 0x324F_4349;
/// Chunk tag of the second message icon's save.
const TAG_MESSAGE_ICON_SECOND: u32 = 0x3243_494D;
/// Chunk tag of the sound part's save.
const TAG_SOUND: u32 = 0x5443_4D42;

/// Form type whose biped component sits at the second component slot
/// (the armour forms).
const FORM_TYPE_COMPONENT_SECOND_A: u8 = 0x18;
/// Form type that shares the second component slot with the armour forms.
const FORM_TYPE_COMPONENT_SECOND_B: u8 = 0x60;
/// Form type whose biped component sits at the first component slot
/// (the weapon forms).
const FORM_TYPE_COMPONENT_FIRST: u8 = 0x1A;
/// Form type of the character-base forms whose sex value selects the
/// per-sex parts in the free accessors below.
const FORM_TYPE_CHARACTER_BASE: u8 = 0x2A;

/// Case-insensitive string equality with a missing string treated as an
/// empty one, returning whether the two strings DIFFER: the comparison
/// rule shared by the string-carrying parts of this component. Two
/// strings differ exactly when neither is empty-or-missing while the
/// case-insensitive comparison fails, or when exactly one of them is
/// non-empty.
fn part_names_differ(first: Option<&str>, second: Option<&str>) -> bool {
    match (first, second) {
        (Some(a), Some(b)) => !a.eq_ignore_ascii_case(b),
        (Some(a), None) => !a.is_empty(),
        (None, Some(b)) => !b.is_empty(),
        (None, None) => false,
    }
}

/// One model part of the biped component: a model path (kept as an
/// optional string; a missing path is the part's null path) plus the
/// part's remaining stored bytes, which no row of this component family
/// interprets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BipedModelPart {
    /// Model path, or None for no path.
    pub path: Option<String>,
    /// Remaining stored bytes of the part, in stored order.
    pub payload: [u8; 20],
}

impl BipedModelPart {
    /// Length of the part's path in bytes; a missing path has length 0.
    fn path_length(&self) -> usize {
        self.path.as_deref().map_or(0, str::len)
    }

    /// Whether this part differs from `other`: the model comparison,
    /// which compares only the two model paths under the shared string
    /// rule.
    fn differs_from(&self, other: &BipedModelPart) -> bool {
        part_names_differ(self.path.as_deref(), other.path.as_deref())
    }
}

/// One icon part of the biped component: an icon path only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BipedIconPart {
    /// Icon path, or None for no path.
    pub path: Option<String>,
}

impl BipedIconPart {
    /// Whether this part differs from `other`, under the shared string
    /// rule applied to the icon paths.
    fn differs_from(&self, other: &BipedIconPart) -> bool {
        part_names_differ(self.path.as_deref(), other.path.as_deref())
    }
}

/// One message icon part of the biped component: an icon path plus one
/// stored word that no row of this component family interprets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BipedMessageIconPart {
    /// Icon path, or None for no path.
    pub path: Option<String>,
    /// Remaining stored bytes of the part, in stored order.
    pub payload: [u8; 4],
}

impl BipedMessageIconPart {
    /// Whether this part differs from `other`, under the shared string
    /// rule applied to the icon paths.
    fn differs_from(&self, other: &BipedMessageIconPart) -> bool {
        part_names_differ(self.path.as_deref(), other.path.as_deref())
    }
}

/// The sound part of the biped component: a sound name plus the part's
/// remaining stored bytes, which no row of this component family
/// interprets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BipedSoundPart {
    /// Sound name, or None for no name.
    pub name: Option<String>,
    /// Remaining stored bytes of the part, in stored order.
    pub payload: Vec<u8>,
}

impl BipedSoundPart {
    /// Length of the part's name in bytes; a missing name has length 0.
    fn name_length(&self) -> usize {
        self.name.as_deref().map_or(0, str::len)
    }

    /// Whether this part differs from `other`, under the shared string
    /// rule applied to the sound names.
    fn differs_from(&self, other: &BipedSoundPart) -> bool {
        part_names_differ(self.name.as_deref(), other.name.as_deref())
    }
}

/// A reference to one part of the biped component, handed to the part
/// virtual-call host when the component runs the parts' first or second
/// virtual entry points over them.
pub enum BipedPartRef<'a> {
    /// One of the two biped models (index 0 or 1).
    BipedModel(&'a mut BipedModelPart),
    /// One of the two world models (index 0 or 1).
    WorldModel(&'a mut BipedModelPart),
    /// One of the two icons (index 0 or 1).
    Icon(&'a mut BipedIconPart),
    /// The sound part.
    Sound(&'a mut BipedSoundPart),
}

/// The parts' own first and second virtual entry points, as the biped
/// component's clear and release operations use them. Each part class
/// implements these entry points in its own code; the component only
/// dispatches them, in its stored order.
pub trait BipedPartVirtualHost {
    /// Run the part's first virtual entry point (its clear operation).
    fn call_first_virtual(&mut self, part: BipedPartRef<'_>);
    /// Run the part's second virtual entry point (its release operation).
    fn call_second_virtual(&mut self, part: BipedPartRef<'_>);
}

/// The save stream and sub-part save entry points as the biped
/// component's save uses them: the raw block writer, the byte-swap
/// mode, and one save entry point per part class.
pub trait BipedSaveHost {
    /// Whether saved blocks are byte-swapped (the stream's global
    /// byte-swap mode).
    fn byte_swap_enabled(&self) -> bool;
    /// Write one tagged block of raw bytes.
    fn write_block(&mut self, tag: u32, data: &[u8]);
    /// Save one model part under its three chunk tags.
    fn save_model(&mut self, model: &BipedModelPart, main_tag: u32, texture_tag: u32, alternate_tag: u32);
    /// Save one model part's texture set under its chunk tag.
    fn save_model_textures(&mut self, model: &BipedModelPart, tag: u32);
    /// Save one icon part under its chunk tag.
    fn save_icon(&mut self, icon: &BipedIconPart, tag: u32);
    /// Save one message icon part under its chunk tag.
    fn save_message_icon(&mut self, icon: &BipedMessageIconPart, tag: u32);
    /// Save the sound part under its chunk tag and second tag value.
    fn save_sound(&mut self, sound: &BipedSoundPart, tag: u32, second: u32);
}

/// The biped model component. Field order follows the component's
/// stored layout: the eight-byte data block (flags word, flag byte and
/// three tail bytes), then the two biped models, the two world models,
/// the two icons, the two message icons and the sound part. Index 0 of
/// each pair is the male part, index 1 the female part.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BipedModel {
    /// Flags word of the data block.
    pub flags: u32,
    /// Flag byte of the data block.
    pub flag_byte: u8,
    /// Remaining three bytes of the eight-byte data block.
    pub data_tail: [u8; 3],
    /// Biped models, male first.
    pub biped_models: [BipedModelPart; 2],
    /// World models, male first.
    pub world_models: [BipedModelPart; 2],
    /// Icons, male first.
    pub icons: [BipedIconPart; 2],
    /// Message icons, male first.
    pub message_icons: [BipedMessageIconPart; 2],
    /// Sound part.
    pub sound: BipedSoundPart,
}

impl BipedModel {
    /// Clear the data block's flags word and flag byte, then run every
    /// part's first virtual entry point (its clear operation) in stored
    /// order: biped model, world model and icon of the first sex, then
    /// of the second sex, then the sound part. The message icons are not
    /// visited, and the data block's tail bytes are left alone.
    pub fn clear_parts(&mut self, host: &mut dyn BipedPartVirtualHost) {
        self.flags = 0;
        self.flag_byte = 0;
        host.call_first_virtual(BipedPartRef::BipedModel(&mut self.biped_models[0]));
        host.call_first_virtual(BipedPartRef::WorldModel(&mut self.world_models[0]));
        host.call_first_virtual(BipedPartRef::Icon(&mut self.icons[0]));
        host.call_first_virtual(BipedPartRef::BipedModel(&mut self.biped_models[1]));
        host.call_first_virtual(BipedPartRef::WorldModel(&mut self.world_models[1]));
        host.call_first_virtual(BipedPartRef::Icon(&mut self.icons[1]));
        host.call_first_virtual(BipedPartRef::Sound(&mut self.sound));
    }

    /// Run every part's second virtual entry point (its release
    /// operation) in the same stored order as the clear operation. The
    /// message icons are not visited and nothing is zeroed.
    pub fn release_parts(&mut self, host: &mut dyn BipedPartVirtualHost) {
        host.call_second_virtual(BipedPartRef::BipedModel(&mut self.biped_models[0]));
        host.call_second_virtual(BipedPartRef::WorldModel(&mut self.world_models[0]));
        host.call_second_virtual(BipedPartRef::Icon(&mut self.icons[0]));
        host.call_second_virtual(BipedPartRef::BipedModel(&mut self.biped_models[1]));
        host.call_second_virtual(BipedPartRef::WorldModel(&mut self.world_models[1]));
        host.call_second_virtual(BipedPartRef::Icon(&mut self.icons[1]));
        host.call_second_virtual(BipedPartRef::Sound(&mut self.sound));
    }

    /// Save the component: the eight-byte data block first (its flags
    /// word byte-swapped in the written copy when the stream's byte-swap
    /// mode is on), then the parts in stored order — the first biped
    /// model and its textures, the first world model, the first icon,
    /// the first message icon, then the same four for the second sex,
    /// and finally the sound part.
    pub fn save(&self, host: &mut dyn BipedSaveHost) {
        let mut block = [0u8; 8];
        block[0..4].copy_from_slice(&self.flags.to_le_bytes());
        block[4] = self.flag_byte;
        block[5..8].copy_from_slice(&self.data_tail);
        if host.byte_swap_enabled() {
            block[0..4].reverse();
        }
        host.write_block(TAG_DATA_BLOCK, &block);
        host.save_model(
            &self.biped_models[0],
            TAG_BIPED_MODEL_FIRST.0,
            TAG_BIPED_MODEL_FIRST.1,
            TAG_BIPED_MODEL_FIRST.2,
        );
        host.save_model_textures(&self.biped_models[0], TAG_BIPED_MODEL_TEXTURES_FIRST);
        host.save_model(
            &self.world_models[0],
            TAG_WORLD_MODEL_FIRST.0,
            TAG_WORLD_MODEL_FIRST.1,
            TAG_WORLD_MODEL_FIRST.2,
        );
        host.save_icon(&self.icons[0], TAG_ICON_FIRST);
        host.save_message_icon(&self.message_icons[0], TAG_MESSAGE_ICON_FIRST);
        host.save_model(
            &self.biped_models[1],
            TAG_BIPED_MODEL_SECOND.0,
            TAG_BIPED_MODEL_SECOND.1,
            TAG_BIPED_MODEL_SECOND.2,
        );
        host.save_model_textures(&self.biped_models[1], TAG_BIPED_MODEL_TEXTURES_SECOND);
        host.save_model(
            &self.world_models[1],
            TAG_WORLD_MODEL_SECOND.0,
            TAG_WORLD_MODEL_SECOND.1,
            TAG_WORLD_MODEL_SECOND.2,
        );
        host.save_icon(&self.icons[1], TAG_ICON_SECOND);
        host.save_message_icon(&self.message_icons[1], TAG_MESSAGE_ICON_SECOND);
        host.save_sound(&self.sound, TAG_SOUND, 0);
    }

    /// Apply the model texture-owner update to the four model parts in
    /// stored order: first biped model, first world model, second biped
    /// model, second world model. `update` is the model parts' own
    /// texture-owner update entry point, which retargets each part's
    /// texture entries at the given owning form token.
    pub fn update_model_texture_owners(
        &mut self,
        owner: u32,
        update: &mut dyn FnMut(&mut BipedModelPart, u32),
    ) {
        update(&mut self.biped_models[0], owner);
        update(&mut self.world_models[0], owner);
        update(&mut self.biped_models[1], owner);
        update(&mut self.world_models[1], owner);
    }

    /// Copy this component from another biped component: the data block
    /// first, then every part in stored order — biped model, world
    /// model, icon and message icon of the first sex, then of the
    /// second sex, then the sound part. A missing source (the other
    /// component is not a biped component) copies nothing.
    pub fn copy_from(&mut self, other: Option<&BipedModel>) {
        let Some(source) = other else {
            return;
        };
        self.flags = source.flags;
        self.flag_byte = source.flag_byte;
        self.data_tail = source.data_tail;
        self.biped_models[0].clone_from(&source.biped_models[0]);
        self.world_models[0].clone_from(&source.world_models[0]);
        self.icons[0].clone_from(&source.icons[0]);
        self.message_icons[0].clone_from(&source.message_icons[0]);
        self.biped_models[1].clone_from(&source.biped_models[1]);
        self.world_models[1].clone_from(&source.world_models[1]);
        self.icons[1].clone_from(&source.icons[1]);
        self.message_icons[1].clone_from(&source.message_icons[1]);
        self.sound.clone_from(&source.sound);
    }

    /// Whether this component differs from another biped component: the
    /// eight-byte data block is compared byte for byte first, then every
    /// part in the copy operation's stored order. A missing other
    /// component (not a biped component) always differs.
    pub fn differs_from(&self, other: Option<&BipedModel>) -> bool {
        let Some(compared) = other else {
            return true;
        };
        if self.flags != compared.flags
            || self.flag_byte != compared.flag_byte
            || self.data_tail != compared.data_tail
        {
            return true;
        }
        if self.biped_models[0].differs_from(&compared.biped_models[0]) {
            return true;
        }
        if self.world_models[0].differs_from(&compared.world_models[0]) {
            return true;
        }
        if self.icons[0].differs_from(&compared.icons[0]) {
            return true;
        }
        if self.message_icons[0].differs_from(&compared.message_icons[0]) {
            return true;
        }
        if self.biped_models[1].differs_from(&compared.biped_models[1]) {
            return true;
        }
        if self.world_models[1].differs_from(&compared.world_models[1]) {
            return true;
        }
        if self.icons[1].differs_from(&compared.icons[1]) {
            return true;
        }
        if self.message_icons[1].differs_from(&compared.message_icons[1]) {
            return true;
        }
        if self.sound.differs_from(&compared.sound) {
            return true;
        }
        false
    }

    /// Whether this component's flags word shares any set bit with the
    /// other component's flags word.
    pub fn flags_overlap(&self, other: &BipedModel) -> bool {
        (self.flags & other.flags) != 0
    }

    /// Whether bit 0x20 of the data block's flag byte is set.
    pub fn flag_bit_20_is_set(&self) -> bool {
        (self.flag_byte & 0x20) != 0
    }

    /// Set or clear bit 0x10 of the data block's flag byte.
    pub fn set_flag_bit_10(&mut self, enable: bool) {
        if enable {
            self.flag_byte |= 0x10;
        } else {
            self.flag_byte &= !0x10;
        }
    }

    /// Whether bit 0x40 of the data block's flag byte is clear.
    pub fn flag_bit_40_is_clear(&self) -> bool {
        (self.flag_byte & 0x40) == 0
    }

    /// Whether the flag at bit `index` of the flags word is set on this
    /// component or inherited from a child form's biped component: a
    /// restricted query for index 1 fails outright when the flags word's
    /// lowest bit is set; otherwise the component's own bit decides, and
    /// when it is clear the child forms of the holder's owning form are
    /// searched in list order, each contributing the biped component its
    /// form type selects (no holder is passed into the recursion).
    pub fn flag_is_set_or_inherited(
        &self,
        index: i32,
        restricted: bool,
        holder: Option<&BipedFlagHolder<'_>>,
    ) -> bool {
        if restricted && index == 1 && (self.flags as u8 & 1) != 0 {
            return false;
        }
        let mut result = (self.flags & (1u32 << ((index as u32) & 31))) != 0;
        if !result {
            if let Some(holder) = holder {
                for child in holder.child_forms {
                    if let Some(component) = biped_component_of_form(Some(child)) {
                        result = component.flag_is_set_or_inherited(index, restricted, None);
                    }
                    if result {
                        break;
                    }
                }
            }
        }
        result
    }

    /// The world model for `index`, with the shared per-sex fallback:
    /// when the requested entry's model path is empty and the index is
    /// 1, entry 0 is used instead.
    pub fn world_model(&self, index: u32) -> &BipedModelPart {
        let mut index = index;
        if self.world_models[index as usize].path_length() == 0 && index == 1 {
            index = 0;
        }
        &self.world_models[index as usize]
    }

    /// The biped model for `index`, under the same per-sex fallback as
    /// the world model access.
    pub fn biped_model(&self, index: u32) -> &BipedModelPart {
        let mut index = index;
        if self.biped_models[index as usize].path_length() == 0 && index == 1 {
            index = 0;
        }
        &self.biped_models[index as usize]
    }

    /// Refresh the world model for `index` through the model parts'
    /// refresh entry point, under the same per-sex fallback as the world
    /// model access, and return the entry point's result.
    pub fn refresh_world_model(
        &mut self,
        index: u32,
        refresh: &mut dyn FnMut(&mut BipedModelPart) -> u32,
    ) -> u32 {
        let mut index = index;
        if self.world_models[index as usize].path_length() == 0 && index == 1 {
            index = 0;
        }
        refresh(&mut self.world_models[index as usize])
    }

    /// Refresh the biped model for `index` through the model parts'
    /// refresh entry point, under the same per-sex fallback as the
    /// biped model access, and return the entry point's result.
    pub fn refresh_biped_model(
        &mut self,
        index: u32,
        refresh: &mut dyn FnMut(&mut BipedModelPart) -> u32,
    ) -> u32 {
        let mut index = index;
        if self.biped_models[index as usize].path_length() == 0 && index == 1 {
            index = 0;
        }
        refresh(&mut self.biped_models[index as usize])
    }

    /// The icon path for `index`, under the same per-sex fallback as the
    /// model accesses (driven by the icon path's own length): a missing
    /// path reads as the empty string.
    pub fn icon_path(&self, index: u32) -> &str {
        let mut index = index;
        if self.icons[index as usize].path.as_deref().map_or(0, str::len) == 0 && index == 1 {
            index = 0;
        }
        self.icons[index as usize].path.as_deref().unwrap_or("")
    }

    /// Visit one biped model through a model-use host: the per-sex
    /// fallback selects the model (the biped models' paths drive it),
    /// the host's cast of this component and the selected model go to
    /// the host's model-use entry point with `value`, and afterwards —
    /// when the sound part has a name — the sound part's value is looked
    /// up in the host's registry and a found holder value is applied
    /// through the host.
    pub fn visit_biped_model(&mut self, host: &mut dyn BipedModelVisitHost, index: u32, value: i32) {
        let mut index = index;
        if self.biped_models[index as usize].path_length() == 0 && index == 1 {
            index = 0;
        }
        let cast_result = host.cast_self(self);
        host.visit_model(cast_result, &mut self.biped_models[index as usize], value);
        if self.sound.name_length() != 0 {
            let id = host.sound_part_value(&mut self.sound);
            if let Some(holder_value) = host.find_holder_value(id) {
                host.apply_holder_value(holder_value);
            }
        }
    }
}

/// The registry and model-use side of the biped component's model visit:
/// the cast of the component to its form-side type, the model-use entry
/// point itself, the sound part's identifying value, and the global
/// registry lookup whose found value is applied back through the host.
pub trait BipedModelVisitHost {
    /// Cast the component to the type the model-use entry point expects;
    /// returns an opaque token for the cast result.
    fn cast_self(&mut self, component: &BipedModel) -> u32;
    /// Run the model-use entry point over one model part.
    fn visit_model(&mut self, cast_result: u32, model: &mut BipedModelPart, value: i32);
    /// The sound part's identifying value (its own value entry point).
    fn sound_part_value(&mut self, sound: &mut BipedSoundPart) -> i32;
    /// Look an identifying value up in the global registry; on a hit,
    /// returns the found holder's stored value.
    fn find_holder_value(&mut self, id: i32) -> Option<u32>;
    /// Apply a found holder value through the host's apply entry point.
    fn apply_holder_value(&mut self, value: u32);
}

/// A form as the biped flag query sees it: its form type and the biped
/// components embedded at its two component slots. Either slot may be
/// absent (the form carries no component there).
pub struct BipedChildForm<'a> {
    /// The form's type byte.
    pub form_type: u8,
    /// Biped component at the first component slot, if any.
    pub component_at_first_slot: Option<&'a BipedModel>,
    /// Biped component at the second component slot, if any.
    pub component_at_second_slot: Option<&'a BipedModel>,
}

/// The holder of the child-form list the biped flag query searches: the
/// child forms of the holder's owning form, in list order.
pub struct BipedFlagHolder<'a> {
    /// Child forms of the owning form, in list order.
    pub child_forms: &'a [BipedChildForm<'a>],
}

/// The biped component embedded in a form, selected by the form's type:
/// the armour form types select the second component slot, the weapon
/// form type selects the first, and every other type (or a missing form)
/// selects nothing.
pub fn biped_component_of_form<'a>(form: Option<&BipedChildForm<'a>>) -> Option<&'a BipedModel> {
    let form = form?;
    match form.form_type {
        FORM_TYPE_COMPONENT_SECOND_A | FORM_TYPE_COMPONENT_SECOND_B => {
            form.component_at_second_slot
        }
        FORM_TYPE_COMPONENT_FIRST => form.component_at_first_slot,
        _ => None,
    }
}

/// A subject (an equipped-item or actor reference) as the free biped
/// accessors see it: it may expose a base form, whose type and sex value
/// select the per-sex part.
pub trait BipedModelSubject {
    /// The subject's base form view: its form type and sex value, or
    /// None when the subject has no base form.
    fn base_form(&self) -> Option<BipedSubjectBase>;
}

/// A base form as the free biped accessors see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BipedSubjectBase {
    /// The base form's type byte.
    pub form_type: u8,
    /// The base form's sex value (0 or 1), selecting the per-sex part.
    pub sex_index: u32,
}

/// The sex index a subject selects: 0 unless the subject has a base form
/// of the character-base type, in which case the base form's own sex
/// value decides.
fn subject_sex_index<S: BipedModelSubject>(subject: &S) -> u32 {
    match subject.base_form() {
        Some(base) if base.form_type == FORM_TYPE_CHARACTER_BASE => base.sex_index,
        _ => 0,
    }
}

/// Refresh the world model of a form's biped component for a subject:
/// without a subject, the first world model is refreshed directly;
/// with one, the subject's sex index selects the model through the
/// component's refresh access. A form that is not a biped form yields
/// nothing.
pub fn refresh_world_model_for<S: BipedModelSubject>(
    component: Option<&mut BipedModel>,
    subject: Option<&S>,
    refresh: &mut dyn FnMut(&mut BipedModelPart) -> u32,
) -> Option<u32> {
    let component = component?;
    match subject {
        None => Some(refresh(&mut component.world_models[0])),
        Some(subject) => {
            let sex = subject_sex_index(subject);
            Some(component.refresh_world_model(sex, refresh))
        }
    }
}

/// The icon path of a form's biped component for a subject: without a
/// subject, the first icon's path (the empty string when it has none);
/// with one, the subject's sex index selects the icon through the
/// component's icon access. A form that is not a biped form yields
/// nothing.
pub fn icon_path_for<'a, S: BipedModelSubject>(
    component: Option<&'a BipedModel>,
    subject: Option<&S>,
) -> Option<&'a str> {
    let component = component?;
    match subject {
        None => Some(component.icons[0].path.as_deref().unwrap_or("")),
        Some(subject) => Some(component.icon_path(subject_sex_index(subject))),
    }
}

/// The world model of a form's biped component for a subject: without a
/// subject, the first world model; with one, the subject's sex index
/// selects the model through the component's world model access. A form
/// that is not a biped form yields nothing.
pub fn world_model_for<'a, S: BipedModelSubject>(
    component: Option<&'a BipedModel>,
    subject: Option<&S>,
) -> Option<&'a BipedModelPart> {
    let component = component?;
    match subject {
        None => Some(&component.world_models[0]),
        Some(subject) => Some(component.world_model(subject_sex_index(subject))),
    }
}

/// The biped model of a form's biped component for a subject: without a
/// subject, the first biped model; with one, the subject's sex index
/// selects the model through the component's biped model access. A form
/// that is not a biped form yields nothing.
pub fn biped_model_for<'a, S: BipedModelSubject>(
    component: Option<&'a BipedModel>,
    subject: Option<&S>,
) -> Option<&'a BipedModelPart> {
    let component = component?;
    match subject {
        None => Some(&component.biped_models[0]),
        Some(subject) => Some(component.biped_model(subject_sex_index(subject))),
    }
}

/// The animation group name list component: the ordered group names of
/// an animated form. A name may be missing (a null entry in the list).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnimationNames {
    /// Group names in list order; None is a missing name.
    pub names: Vec<Option<String>>,
}

impl AnimationNames {
    /// Whether this list differs from another animation component: a
    /// missing other component (not an animation component) always
    /// differs; otherwise the lists are walked in step — a missing name
    /// differs from a present one, two present names differ under the
    /// case-insensitive comparison, and a length mismatch differs.
    pub fn differs_from(&self, other: Option<&AnimationNames>) -> bool {
        let Some(other) = other else {
            return true;
        };
        let mut mine = self.names.iter();
        let mut theirs = other.names.iter();
        loop {
            match (mine.next(), theirs.next()) {
                (None, None) => return false,
                (Some(_), None) | (None, Some(_)) => return true,
                (Some(a), Some(b)) => match (a, b) {
                    (None, None) => {}
                    (None, Some(_)) | (Some(_), None) => return true,
                    (Some(x), Some(y)) => {
                        if !x.eq_ignore_ascii_case(y) {
                            return true;
                        }
                    }
                },
            }
        }
    }
}
