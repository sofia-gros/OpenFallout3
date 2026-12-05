//! Form registry helpers: the form-type index lookup with its
//! one-entry cache, the sparse token array the altered-form list
//! is built on, the global form lookups by ID and by editor ID,
//! the registry cleanup, the form unregistration, and the
//! mark-altered pair.
//!
//! The registries themselves are global objects in the original;
//! the port keeps them in one struct whose maps are plain
//! associative containers — the observable behaviour of every row
//! here is the lookup, removal and cleanup result, not the
//! originals' internal hashing. Form identity inside the altered
//! list is a caller-supplied token, as in the other w01 modules.

use crate::form_core::FormCore;
use std::collections::HashMap;

/// Look up a form type's index by its key in the form-type table:
/// a one-entry cache (the last key looked up and the index it
/// resolved to) is consulted first; on a table hit the cache is
/// updated and the index returned; on a miss the cache is left
/// untouched and 0 is returned. The original's table holds 103
/// entries; the port takes the entry keys as supplied values
/// because the table is filled in at engine initialisation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FormTypeIndexCache {
    /// The last key that was looked up successfully.
    pub cached_key: u32,
    /// The index that key resolved to.
    pub cached_index: i32,
}

impl FormTypeIndexCache {
    /// Resolve a key to its table index through the cache.
    pub fn form_type_index(&mut self, key: u32, table_keys: &[u32]) -> i32 {
        if key == self.cached_key {
            return self.cached_index;
        }
        for (index, entry_key) in table_keys.iter().enumerate() {
            if *entry_key == key {
                self.cached_index = index as i32;
                self.cached_key = key;
                return index as i32;
            }
        }
        0
    }
}

/// A sparse array of tokens: a slot array in which empty slots
/// hold 0, a size (the number of slots in use), and a live count
/// (the number of non-empty slots). The original stores the slots
/// behind a pointer and the two counts in the array object; the
/// port's slot vector's length is the size.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SparseTokenArray {
    /// The slots; 0 marks an empty slot.
    pub slots: Vec<u32>,
    /// The number of non-empty slots.
    pub live_count: u32,
}

impl SparseTokenArray {
    /// Take the element at an index: an index at or past the size
    /// yields 0 and changes nothing. Otherwise the slot is
    /// emptied, a non-empty element decrements the live count, and
    /// taking the last slot shrinks the size by one. The taken
    /// element is returned.
    pub fn take_at(&mut self, index: usize) -> u32 {
        if index >= self.slots.len() {
            return 0;
        }
        let element = self.slots[index];
        self.slots[index] = 0;
        if element != 0 {
            self.live_count -= 1;
        }
        if index == self.slots.len() - 1 {
            self.slots.pop();
        }
        element
    }

    /// Remove the element at an index, with exactly the take-at
    /// side effects; the removed element is discarded.
    pub fn remove_at(&mut self, index: usize) {
        self.take_at(index);
    }

    /// Add a token sparsely: a zero token changes nothing and
    /// yields the all-ones index. Otherwise the first empty slot
    /// is filled (the live count incremented, that index yielded),
    /// or, when no slot is empty, the token is appended at the
    /// size (both counts grow, the old size yielded).
    pub fn push_sparse(&mut self, token: u32) -> u32 {
        if token == 0 {
            return u32::MAX;
        }
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if *slot == 0 {
                *slot = token;
                self.live_count += 1;
                return index as u32;
            }
        }
        let index = self.slots.len() as u32;
        self.slots.push(token);
        self.live_count += 1;
        index
    }

    /// The index of the first slot holding a token, when present.
    pub fn position_of(&self, token: u32) -> Option<usize> {
        self.slots.iter().position(|slot| *slot == token)
    }

    /// Empty the array completely: every slot zeroed, the live
    /// count and the size both zero.
    pub fn clear_slots(&mut self) {
        self.slots.clear();
        self.live_count = 0;
    }
}

/// The global form registries: the by-ID registry, the
/// by-editor-ID registry, and the altered-form list. Each is
/// optional in the original (a null global), and the port keeps
/// that presence distinction.
#[derive(Clone, Debug, Default)]
pub struct FormRegistries {
    /// The registry keyed by form ID.
    pub by_id: Option<HashMap<u32, u32>>,
    /// The registry keyed by editor ID.
    pub by_editor_id: Option<HashMap<String, u32>>,
    /// The altered-form list.
    pub altered: Option<SparseTokenArray>,
}

impl FormRegistries {
    /// Look a form up by ID through the by-ID registry: a missing
    /// registry or a failed lookup yields 0.
    pub fn lookup_by_id(&self, id: u32) -> u32 {
        match &self.by_id {
            Some(registry) => registry.get(&id).copied().unwrap_or(0),
            None => 0,
        }
    }

    /// Look a form up by editor ID: the name must be present and
    /// non-empty, the registry must exist, and the lookup must
    /// succeed; every other case yields 0.
    pub fn lookup_by_editor_id(&self, editor_id: Option<&str>) -> u32 {
        let Some(editor_id) = editor_id else {
            return 0;
        };
        if editor_id.is_empty() {
            return 0;
        }
        match &self.by_editor_id {
            Some(registry) => registry.get(editor_id).copied().unwrap_or(0),
            None => 0,
        }
    }

    /// Clear the global registries: the by-ID and by-editor-ID
    /// registries are destroyed and their presence cleared; the
    /// altered-form list has every slot zeroed and both counts
    /// zeroed, is destroyed, and its presence cleared.
    pub fn clear_all(&mut self) {
        self.by_id = None;
        self.by_editor_id = None;
        if let Some(altered) = &mut self.altered {
            altered.clear_slots();
        }
        self.altered = None;
    }
}

/// The collaborator the unregistration reaches outside the
/// registries: a global object that is notified with the form's
/// ID once the registry removals are done.
pub trait UnregisterHost {
    /// Notify the global object that a form ID is going away.
    fn notify_form_removed(&mut self, form_id: u32);
}

impl FormCore {
    /// Unregister this form: when the form's flags bit 14 is set,
    /// nothing happens. Otherwise the by-ID registry, when
    /// present, removes this form's ID; the altered-form list,
    /// when present, is scanned in slot order for this form's
    /// token and the first match is removed with the array's
    /// take-at side effects; finally the host's global object,
    /// when present, is notified with the form ID.
    pub fn unregister(
        &self,
        form_token: u32,
        registries: &mut FormRegistries,
        host: Option<&mut dyn UnregisterHost>,
    ) {
        if (self.flags >> 14) & 1 != 0 {
            return;
        }
        if let Some(registry) = &mut registries.by_id {
            registry.remove(&self.form_id);
        }
        if let Some(altered) = &mut registries.altered {
            if let Some(index) = altered.position_of(form_token) {
                altered.remove_at(index);
            }
        }
        if let Some(host) = host {
            host.notify_form_removed(self.form_id);
        }
    }

    /// Mark or unmark this form as altered. Marking: when the
    /// form is not already altered (flags bit 1), is not
    /// temporary (flags bit 14), and the altered-form list is
    /// present, the list is scanned for this form's token and the
    /// form is added sparsely when absent; the altered bit is
    /// then set regardless. Unmarking: when the form is altered
    /// and the list is present, the first matching slot is
    /// removed with the array's take-at side effects; the altered
    /// bit is then cleared regardless.
    pub fn mark_altered(
        &mut self,
        altered: bool,
        form_token: u32,
        registries: &mut FormRegistries,
    ) {
        if altered {
            let is_altered = (self.flags >> 1) & 1 != 0;
            let is_temporary = (self.flags >> 14) & 1 != 0;
            if !is_altered && !is_temporary {
                if let Some(list) = &mut registries.altered {
                    if list.position_of(form_token).is_none() {
                        list.push_sparse(form_token);
                    }
                }
            }
            self.flags |= 2;
        } else {
            let is_altered = (self.flags >> 1) & 1 != 0;
            if is_altered {
                if let Some(list) = &mut registries.altered {
                    if let Some(index) = list.position_of(form_token) {
                        list.remove_at(index);
                    }
                }
            }
            self.flags &= !2;
        }
    }
}

/// The collaborators the registered-reference row reaches
/// outside itself: the by-ID registry's remove and insert entry
/// points and the global object's change notification. In the
/// original these objects are dereferenced unconditionally once
/// the row's own gates pass, so the port takes the host as always
/// present.
pub trait RegisteredReferenceHost {
    /// Remove a key from the by-ID registry.
    fn remove_registry_key(&mut self, key: u32);
    /// Notify the global object that a key is changing.
    fn notify_reference_changed(&mut self, key: u32);
    /// Insert a key into the by-ID registry, registered to the
    /// holder's token.
    fn insert_registry_key(&mut self, key: u32, holder_token: u32);
}

/// A holder of one registered reference: its stored flags word
/// (bit 14 is the temporary flag) and the registered key it
/// currently holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegisteredReferenceHolder {
    /// The stored flags word.
    pub flags: u32,
    /// The currently held reference key (0 when none).
    pub reference_key: u32,
}

impl RegisteredReferenceHolder {
    /// Set the registered reference: an equal value changes
    /// nothing. When the holder's flags bit 14 is clear, a
    /// non-zero old key is removed from the by-ID registry; then,
    /// when the notify flag is set and the old key is non-zero,
    /// the global object is notified with the old key; then a
    /// non-zero new value is inserted into the registry against
    /// this holder. The stored key becomes the new value
    /// regardless (also when bit 14 is set, with no registry
    /// traffic at all).
    pub fn set_registered_reference(
        &mut self,
        value: u32,
        notify: bool,
        holder_token: u32,
        host: &mut dyn RegisteredReferenceHost,
    ) {
        let old = self.reference_key;
        if value == old {
            return;
        }
        if (self.flags >> 14) & 1 == 0 {
            if old != 0 {
                host.remove_registry_key(old);
            }
            if notify && old != 0 {
                host.notify_reference_changed(old);
            }
            if value != 0 {
                host.insert_registry_key(value, holder_token);
            }
        }
        self.reference_key = value;
    }
}
