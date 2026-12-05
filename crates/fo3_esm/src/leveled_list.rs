//! Leveled-list components: the entry selection for a level, the
//! selection-container fill, the reference-driven fill, the save
//! of the list, the difference test and the zero construction.
//!
//! Casts, virtual-slot results and the selection container appear
//! as host traits or supplied values, as in the other w01 modules:
//! each carries exactly the result the original branches on. The
//! global random generator is a host trait; its entry point is
//! always called with -1 in this family.

use crate::form_core::RecordSaveBuffer;

/// The global random generator: one draw returns the next value.
pub trait RandomGenerator {
    /// Draw the next value (the original's entry point is called
    /// with -1).
    fn draw(&mut self) -> u32;
}

/// Extra data attached to a leveled entry.
pub trait LeveledEntryExtra {
    /// Whether the extra data is in its empty state.
    fn is_empty(&self) -> bool;
    /// Whether this extra data differs from another.
    fn differs_from(&self, other: &dyn LeveledEntryExtra) -> bool;
    /// Save the extra data.
    fn save(&self);
}

/// A form referenced by a leveled entry.
pub struct LeveledForm<'a> {
    /// The form's ID.
    pub form_id: u32,
    /// Whether the form can be selected into a container.
    pub can_select: bool,
    /// The form's nested leveled list, when the leveled-list field
    /// selector resolves one for it.
    pub nested_list: Option<&'a LeveledList<'a>>,
}

/// One entry of a leveled list.
pub struct LeveledEntry<'a> {
    /// The entry's form.
    pub form: Option<&'a LeveledForm<'a>>,
    /// The entry's level.
    pub level: u16,
    /// The entry's count.
    pub count: u16,
    /// The entry's extra data.
    pub extra: Option<&'a dyn LeveledEntryExtra>,
}

/// A container that selections are filled into.
pub trait SelectionContainer<'a> {
    /// Add one selected form with its quantity and extra data.
    fn add_selection(
        &mut self,
        form: &'a LeveledForm<'a>,
        quantity: u16,
        extra: Option<&'a dyn LeveledEntryExtra>,
    );
    /// Trim the container to the given count.
    fn trim_to_count(&mut self, count: u16);
    /// Merge another container of the same kind into this one.
    fn absorb(&mut self, other: &Self);
}

/// A leveled list: its entries in list order (a node may hold no
/// entry), its chance byte and its flags byte.
pub struct LeveledList<'a> {
    /// The list nodes in order; a node may hold no entry.
    pub nodes: Vec<Option<LeveledEntry<'a>>>,
    /// The chance-none byte.
    pub chance_none: u8,
    /// The flags byte: bit 0 calculates from all levels below,
    /// bit 1 uses all entries, bit 2 is the chance-over-all mode.
    pub flags: u8,
    /// The chance global's form ID, when a global is held.
    pub chance_global_form_id: Option<u32>,
    /// The stored dword at +0x14.
    pub stored_dword_14: u32,
    /// The stored dword at +0x18.
    pub stored_dword_18: u32,
    /// The maximum level difference (a virtual-slot result).
    pub max_level_difference: i32,
    /// Whether all levels below are calculated (a getter result).
    pub calculate_all_below: bool,
    /// The first compared getter value (a virtual-slot result).
    pub compared_value_a: u32,
    /// The second compared getter value (a virtual-slot result).
    pub compared_value_b: u32,
    /// The level global token, compared by identity.
    pub level_global: Option<usize>,
}

impl<'a> LeveledList<'a> {
    /// Construct the list state with every field zero: the dwords
    /// at +0x04, +0x08, +0x14, +0x18 and +0x10 are zero and the
    /// bytes at +0x0C and +0x0D are zero. (The original also
    /// installs its vtable pointer, which the port does not
    /// model.)
    pub fn new_empty() -> Self {
        LeveledList {
            nodes: Vec::new(),
            chance_none: 0,
            flags: 0,
            chance_global_form_id: None,
            stored_dword_14: 0,
            stored_dword_18: 0,
            max_level_difference: 0,
            calculate_all_below: false,
            compared_value_a: 0,
            compared_value_b: 0,
            level_global: None,
        }
    }

    /// Whether the list holds no entry at all.
    fn list_is_empty(&self) -> bool {
        self.nodes.iter().all(|node| node.is_none())
    }

    /// Select one entry for the given level, writing the chosen
    /// form, count and extra data into the out parameters.
    #[allow(clippy::too_many_arguments)]
    pub fn select_for_level(
        &self,
        level: u16,
        out_form: &mut Option<&'a LeveledForm<'a>>,
        out_count: &mut u16,
        out_extra: &mut Option<&'a dyn LeveledEntryExtra>,
        recurse: bool,
        use_difference: i32,
        random: &mut dyn RandomGenerator,
    ) {
        *out_form = None;
        *out_count = 0;
        *out_extra = None;
        let chance = self.chance_none;
        if chance > 0 {
            let roll = random.draw() % 100;
            if (roll as i32) < chance as i32 {
                return;
            }
        }

        let mut minimum_level = level as i32;
        if ((self.flags & 1) != 0 && use_difference == 0) || use_difference > 0 {
            let difference = self.max_level_difference;
            if difference != 0 {
                minimum_level = level as i32 - difference;
            } else {
                minimum_level = -1;
            }
        }

        let mut candidate_count: u32 = 1;
        let mut best_level: u32 = 0;
        let mut best_node: Option<usize> = None;
        let mut at_minimum = false;
        for (index, node) in self.nodes.iter().enumerate() {
            if let Some(entry) = node {
                let entry_level = entry.level as i32;
                if entry_level > level as i32 {
                    break;
                }
                if entry_level > best_level as i32 && (best_level == 0 || !at_minimum) {
                    if entry_level >= minimum_level {
                        at_minimum = true;
                    }
                    candidate_count = 1;
                    best_node = Some(index);
                    best_level = entry_level as u32;
                } else {
                    candidate_count += 1;
                }
            }
        }
        let Some(best_index) = best_node else {
            return;
        };

        let mut pick = random.draw() % candidate_count;
        let mut index = best_index;
        while pick != 0 {
            index += 1;
            pick -= 1;
            if index >= self.nodes.len() {
                return;
            }
        }
        let entry = self.nodes[index].as_ref().unwrap();
        let mut chosen_form = entry.form;
        let mut chosen_count = entry.count;
        let mut chosen_extra = entry.extra;
        if let Some(form) = chosen_form {
            if let Some(sub_list) = form.nested_list {
                if recurse {
                    let mut sub_form = None;
                    let mut sub_count = 0;
                    let mut sub_extra = None;
                    sub_list.select_for_level(
                        level,
                        &mut sub_form,
                        &mut sub_count,
                        &mut sub_extra,
                        recurse,
                        use_difference,
                        random,
                    );
                    chosen_form = sub_form;
                    chosen_count = sub_count * chosen_count;
                    if sub_extra.is_some() {
                        chosen_extra = sub_extra;
                    }
                }
            }
        }
        *out_form = chosen_form;
        *out_count = chosen_count;
        *out_extra = chosen_extra;
    }

    /// Fill the given container with selections for the level.
    pub fn fill_container<C: SelectionContainer<'a>>(
        &self,
        level: u16,
        count: u16,
        container: Option<&mut C>,
        mode: i32,
        random: &mut dyn RandomGenerator,
    ) where
        C: Default,
    {
        let mut level = level;
        if level < 1 {
            level = 1;
        }
        if let Some(container) = container {
            if count > 0 {
                let mut selection_level = level as u32;
                if ((self.flags & 1) != 0 && mode == 0) || mode > 0 {
                    let mut max_level: u16 = 0;
                    let mut index = 0;
                    while index < self.nodes.len()
                        && (index + 1 < self.nodes.len() || self.nodes[index].is_some())
                    {
                        let entry_level = self.nodes[index].as_ref().unwrap().level;
                        if entry_level > max_level {
                            max_level = entry_level;
                        }
                        index += 1;
                    }
                    if (max_level as u32) < selection_level {
                        selection_level = max_level as u32;
                    }
                }
                let mut selected = C::default();
                if (self.flags & 2) != 0 {
                    for _ in 0..count {
                        let mut selected_form = None;
                        let mut selected_quantity = 0;
                        let mut selected_extra = None;
                        self.select_for_level(
                            selection_level as u16,
                            &mut selected_form,
                            &mut selected_quantity,
                            &mut selected_extra,
                            false,
                            mode,
                            random,
                        );
                        if let Some(form) = selected_form {
                            if selected_quantity != 0 {
                                if let Some(nested) = form.nested_list {
                                    nested.fill_container(
                                        level,
                                        selected_quantity,
                                        Some(&mut selected),
                                        mode,
                                        random,
                                    );
                                } else if form.can_select {
                                    selected.add_selection(form, selected_quantity, selected_extra);
                                }
                            }
                        }
                    }
                } else {
                    let mut selected_form = None;
                    let mut selected_quantity = 0;
                    let mut selected_extra = None;
                    if (self.flags & 4) != 0 {
                        let chance = self.chance_none;
                        let roll = random.draw() % 100;
                        if (roll as i32) < chance as i32 {
                            // The roll failed: nothing is selected
                            // from the entries below.
                        } else {
                            let mut index = 0;
                            while index < self.nodes.len()
                                && (index + 1 < self.nodes.len() || self.nodes[index].is_some())
                            {
                                let entry = self.nodes[index].as_ref().unwrap();
                                index += 1;
                                selected_form = entry.form;
                                selected_quantity = entry.count;
                                selected_extra = entry.extra;
                                if let Some(form) = selected_form {
                                    if selected_quantity != 0 {
                                        if let Some(nested) = form.nested_list {
                                            nested.fill_container(
                                                level,
                                                selected_quantity,
                                                Some(&mut selected),
                                                mode,
                                                random,
                                            );
                                        } else if form.can_select {
                                            selected.add_selection(
                                                form,
                                                selected_quantity,
                                                selected_extra,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        self.select_for_level(
                            selection_level as u16,
                            &mut selected_form,
                            &mut selected_quantity,
                            &mut selected_extra,
                            false,
                            mode,
                            random,
                        );
                        if let Some(form) = selected_form {
                            if selected_quantity != 0 {
                                if let Some(nested) = form.nested_list {
                                    nested.fill_container(
                                        level,
                                        selected_quantity,
                                        Some(&mut selected),
                                        mode,
                                        random,
                                    );
                                } else if form.can_select {
                                    selected.add_selection(form, selected_quantity, selected_extra);
                                }
                            }
                        }
                    }
                    selected.trim_to_count(count);
                }
                container.absorb(&selected);
            }
        }
    }

    /// Save the list: the chance byte, the flags byte, the chance
    /// global's form ID when a global is held, then one entry
    /// record per node. The record's fields are byte-swapped
    /// before the write and restored after it when the buffer's
    /// swap mode is on.
    pub fn save_list(&self, buffer: &mut RecordSaveBuffer) {
        buffer.write_byte_chunk(0x444c_564c, self.chance_none);
        buffer.write_byte_chunk(0x464c_564c, self.flags);
        if let Some(form_id) = self.chance_global_form_id {
            buffer.write_chunk_value(0x474c_564c, form_id);
        }
        for node in &self.nodes {
            let Some(entry) = node else {
                break;
            };
            let mut level_word = entry.level;
            let mut form_id = entry.form.unwrap().form_id;
            let mut count_word = entry.count;
            if buffer.swap_bytes {
                form_id = form_id.swap_bytes();
                level_word = level_word.swap_bytes();
                count_word = count_word.swap_bytes();
            }
            let mut record = [0u8; 12];
            record[0..2].copy_from_slice(&count_word.to_le_bytes());
            record[4..8].copy_from_slice(&form_id.to_le_bytes());
            record[8..10].copy_from_slice(&level_word.to_le_bytes());
            buffer.write_chunk(0x4f4c_564c, &record);
            if let Some(extra) = entry.extra {
                extra.save();
            }
        }
    }

    /// The leveled-list difference test: a failed cast differs;
    /// otherwise the compared getters, the level global and every
    /// entry decide.
    pub fn differs_from_list(&self, other: Option<&LeveledList<'a>>) -> bool {
        let Some(other) = other else {
            return true;
        };
        if self.calculate_all_below != other.calculate_all_below {
            return true;
        }
        if self.compared_value_a != other.compared_value_a {
            return true;
        }
        if self.compared_value_b != other.compared_value_b {
            return true;
        }
        if ((self.flags & 2) != 0) != ((other.flags & 2) != 0) {
            return true;
        }
        if self.level_global != other.level_global {
            return true;
        }
        if self.list_is_empty() != other.list_is_empty() {
            return true;
        }
        if !self.list_is_empty() {
            let mut mine = self.nodes.iter();
            let mut theirs = other.nodes.iter();
            loop {
                let a = mine.next();
                let b = theirs.next();
                if a.is_none() && b.is_none() {
                    break;
                }
                if let (Some(Some(entry_a)), Some(Some(entry_b))) = (a, b) {
                    if entry_a.form.map(|form| form.form_id) != entry_b.form.map(|form| form.form_id)
                    {
                        return true;
                    }
                    if entry_a.level != entry_b.level {
                        return true;
                    }
                    if entry_a.count != entry_b.count {
                        return true;
                    }
                    if entry_a.extra.is_some() && entry_b.extra.is_none() {
                        if !entry_a.extra.unwrap().is_empty() {
                            return true;
                        }
                    }
                    if entry_a.extra.is_none() && entry_b.extra.is_some() {
                        if !entry_b.extra.unwrap().is_empty() {
                            return true;
                        }
                    }
                    if let (Some(extra_a), Some(extra_b)) = (entry_a.extra, entry_b.extra) {
                        if extra_a.differs_from(extra_b) {
                            return true;
                        }
                    }
                }
                if a.is_none() || b.is_none() {
                    return true;
                }
            }
            if self.nodes.len() != other.nodes.len() {
                return true;
            }
        } else if !other.list_is_empty() {
            return true;
        }
        false
    }
}

/// A reference whose extra data and level drive a container fill.
pub trait LeveledReference<'a> {
    /// Read the extra data's multiplier and force values (the
    /// extra-data object at the reference +0x40, called with a
    /// multiplier of 1.0 and a force of 0).
    fn extra_multiplier_and_force(&self) -> (f32, i32);
    /// The reference's level (called with argument true).
    fn reference_level(&self) -> u32;
}

/// Fill a container from a reference: the level is scaled by the
/// extra data's multiplier, floored and clamped to at least 1,
/// then the list fill runs with a count of 1 and the force value.
pub fn fill_container_from_reference<'a, C: SelectionContainer<'a> + Default>(
    list: &LeveledList<'a>,
    reference: Option<&dyn LeveledReference<'a>>,
    container: Option<&mut C>,
    random: &mut dyn RandomGenerator,
) {
    let (Some(reference), Some(container)) = (reference, container) else {
        return;
    };
    let (multiplier, force) = reference.extra_multiplier_and_force();
    let level = reference.reference_level();
    let scaled = (level as f32 * multiplier).floor();
    let mut count_value = scaled as i32;
    if count_value < 1 {
        count_value = 1;
    }
    list.fill_container(
        count_value as u16,
        1,
        Some(container),
        force,
        random,
    );
}
