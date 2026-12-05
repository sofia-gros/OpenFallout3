//! Small single-value form components and the tiny state rows
//! around them: the stored-dword value components and their copy
//! and difference rows, the image-space modifier holder and its
//! save and difference rows, the stat value with its source
//! override and flag-byte getters, the global random draw, and
//! the two leveled-list sub-object selectors.
//!
//! Casts of a source component appear as optional views, as in
//! the other w01 modules: the option carries exactly the cast
//! result the original branches on (each row's cast uses its own
//! runtime type pair, named in the rows that differ only by it).

use crate::form_core::{fixup_form_id, FormFileView, RecordSaveBuffer};

/// A component holding one stored dword value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DwordValueComponent {
    /// The stored value.
    pub value: u32,
}

impl DwordValueComponent {
    /// Construct the component in its default state: the stored
    /// value is 100. (The original also installs its vtable
    /// pointer, which the port does not model.)
    pub fn with_default_value() -> Self {
        DwordValueComponent { value: 100 }
    }

    /// Reset the stored value to 100.
    pub fn reset_value(&mut self) {
        self.value = 100;
    }

    /// Copy the stored value from a source component of the first
    /// cast family: a failed cast changes nothing.
    pub fn copy_value_from_component_a(&mut self, source: Option<&DwordValueComponent>) {
        if let Some(source) = source {
            self.value = source.value;
        }
    }

    /// Copy the stored value from a source component of the
    /// second cast family: a failed cast changes nothing.
    pub fn copy_value_from_component_b(&mut self, source: Option<&DwordValueComponent>) {
        if let Some(source) = source {
            self.value = source.value;
        }
    }

    /// Compare against a source component of the first cast
    /// family: a failed cast differs; otherwise the stored values
    /// decide.
    pub fn differs_from_value_component_a(&self, source: Option<&DwordValueComponent>) -> bool {
        let Some(source) = source else {
            return true;
        };
        self.value != source.value
    }
}

/// An image-space modifier object as the holder's save row sees
/// it: an identity token (the pointer the difference row
/// compares) and the stored dword the save row writes out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageSpaceModifierObject {
    /// The object's identity token.
    pub token: u32,
    /// The stored dword written by the save row.
    pub stored_value: u32,
}

/// A component holding one image-space modifier object.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImageSpaceModifierHolder {
    /// The held modifier object, when present.
    pub modifier: Option<ImageSpaceModifierObject>,
}

impl ImageSpaceModifierHolder {
    /// Construct the holder in its default state: no modifier is
    /// held. (The original also installs its vtable pointer,
    /// which the port does not model.)
    pub fn empty() -> Self {
        ImageSpaceModifierHolder { modifier: None }
    }

    /// Save the held modifier: when a modifier object is held,
    /// its stored dword is written as a 'MANM' chunk value in the
    /// global record save buffer.
    pub fn save_modifier(&self, buffer: &mut RecordSaveBuffer) {
        if let Some(modifier) = &self.modifier {
            buffer.write_chunk_value(0x4d41_4e4d, modifier.stored_value);
        }
    }

    /// Compare against another modifier holder component: a
    /// failed cast differs; otherwise the held modifier objects
    /// decide (two holders holding the same object are the same).
    pub fn differs_from_modifier_component(
        &self,
        other: Option<&ImageSpaceModifierHolder>,
    ) -> bool {
        let Some(other) = other else {
            return true;
        };
        self.modifier.map(|modifier| modifier.token) != other.modifier.map(|modifier| modifier.token)
    }

    /// Resolve the held modifier from its stored form ID: during
    /// loading the held field carries the raw form ID instead of
    /// an object. With a context, the ID is first fixed up
    /// against the context's last file (the file-at-index walk
    /// with index -1 supplies that file). The lookup seam then
    /// resolves the ID to a modifier object (the global form
    /// lookup plus its type cast), and the result — object or
    /// nothing — replaces the held field either way. When the
    /// resolution fails, the failure is reported through the
    /// report seam with the owner description the context
    /// supplies.
    pub fn resolve_modifier(
        &mut self,
        context: Option<&dyn ModifierResolveContext>,
        lookup: impl FnOnce(u32) -> Option<ImageSpaceModifierObject>,
        report: impl FnOnce(ModifierResolveFailure),
    ) {
        let Some(held) = self.modifier else {
            return;
        };
        let mut form_id = held.token;
        if let Some(context) = context {
            fixup_form_id(&mut form_id, context.last_file());
        }
        self.modifier = lookup(form_id);
        if self.modifier.is_none() {
            let failure = match context {
                None => ModifierResolveFailure::UnknownOwner { form_id },
                Some(context) => match context.editor_name() {
                    Some(name) => ModifierResolveFailure::OwnerName {
                        form_id,
                        owner_name: name.to_string(),
                    },
                    None => ModifierResolveFailure::OwnerFormId {
                        form_id,
                        owner_id: context.form_id(),
                    },
                },
            };
            report(failure);
        }
    }
}

/// The context form as the modifier resolution sees it: the file
/// list it can fix form IDs up against, its editor name, and its
/// own form ID.
pub trait ModifierResolveContext {
    /// The context's last file (the file-at-index result for
    /// index -1), when the context has any file.
    fn last_file(&self) -> Option<&dyn FormFileView>;
    /// The context's editor name, when its editor-name test
    /// passes (a non-empty editor name).
    fn editor_name(&self) -> Option<&str>;
    /// The context's own form ID.
    fn form_id(&self) -> u32;
}

/// A failed modifier resolution, as reported by the resolve row:
/// the unresolved form ID and the owner description selected by
/// the context (its editor name when the name test passes, its
/// form ID otherwise, and no owner at all without a context).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModifierResolveFailure {
    /// No context was supplied.
    UnknownOwner {
        /// The unresolved form ID.
        form_id: u32,
    },
    /// The context's editor-name test failed; the owner is
    /// described by its form ID.
    OwnerFormId {
        /// The unresolved form ID.
        form_id: u32,
        /// The owner context's form ID.
        owner_id: u32,
    },
    /// The context's editor-name test passed; the owner is
    /// described by its editor name.
    OwnerName {
        /// The unresolved form ID.
        form_id: u32,
        /// The owner context's editor name.
        owner_name: String,
    },
}

/// A stat value's source object: the port keeps the one field the
/// effective-value row reads, its stored float.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatSource {
    /// The source's stored float value.
    pub value: f32,
}

/// A stat value: a stored base byte, a flag byte, and an optional
/// source object that overrides the base.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatValue {
    /// The stored base byte.
    pub base: u8,
    /// The flag byte (bits 0, 1 and 2 are the three flag
    /// getters).
    pub flags: u8,
    /// The source object, when attached.
    pub source: Option<StatSource>,
}

impl StatValue {
    /// Clear the state: the base byte is zeroed, the flag byte is
    /// zeroed, and the source pointer is zeroed, in that order.
    pub fn clear_state(&mut self) {
        self.base = 0;
        self.flags = 0;
        self.source = None;
    }

    /// The effective value: when a source object is attached, its
    /// stored float is converted to an integer with truncation
    /// and the low byte of that integer is the value; otherwise
    /// the stored base byte is the value.
    pub fn effective_value(&self) -> u8 {
        if let Some(source) = &self.source {
            return (source.value as i32) as u8;
        }
        self.base
    }

    /// Flag byte bit 0.
    pub fn flag_bit_0(&self) -> bool {
        self.flags & 1 != 0
    }

    /// Flag byte bit 1.
    pub fn flag_bit_1(&self) -> bool {
        (self.flags >> 1) & 1 != 0
    }

    /// Flag byte bit 2.
    pub fn flag_bit_2(&self) -> bool {
        (self.flags >> 2) & 1 != 0
    }
}

/// The global random generator, as the random draw row sees it.
pub trait RandomGenerator {
    /// Draw the next random value; the argument is the row's seed
    /// argument (-1 in the original's call).
    fn draw(&mut self, seed: i32) -> u32;
}

/// Draw a random value from the global generator and discard it:
/// the generator is called with -1 and its result is dropped.
pub fn draw_and_discard_random(generator: &mut dyn RandomGenerator) {
    let _ = generator.draw(-1);
}

/// A value sub-object reached through a form, as the value
/// selector row sees it: its virtual value entry point (vtable
/// slot +0x10).
pub trait ValueSubObject {
    /// The sub-object's virtual value call.
    fn virtual_value(&mut self) -> i32;
}

/// A form as the value selector row sees it: its type byte and
/// the three embedded value sub-objects the resolver can return
/// (at the form's +0x68, +0x94 and +0xb0 positions).
pub trait ValueSubObjectForm {
    /// The form's type byte.
    fn form_type(&self) -> u8;
    /// The sub-object at the first embedded position, when the
    /// form carries one there.
    fn sub_object_first(&mut self) -> Option<&mut dyn ValueSubObject>;
    /// The sub-object at the second embedded position.
    fn sub_object_second(&mut self) -> Option<&mut dyn ValueSubObject>;
    /// The sub-object at the third embedded position.
    fn sub_object_third(&mut self) -> Option<&mut dyn ValueSubObject>;
}

/// Resolve a form's value sub-object and call its virtual value
/// entry point: the resolver (a collaborator whose home row sits
/// in another chunk) yields the first embedded sub-object for
/// form type 0x18, the second for type 0x28, the third for types
/// 0x2a and 0x2b, and nothing for any other type or a missing
/// form. When a sub-object is resolved, its value call is
/// tail-called; otherwise the result is 0.
pub fn form_value_sub_object_result(form: Option<&mut dyn ValueSubObjectForm>) -> i32 {
    let Some(form) = form else {
        return 0;
    };
    let resolved = match form.form_type() {
        0x18 => form.sub_object_first(),
        0x28 => form.sub_object_second(),
        0x2a | 0x2b => form.sub_object_third(),
        _ => None,
    };
    match resolved {
        Some(sub_object) => sub_object.virtual_value(),
        None => 0,
    }
}

/// A form as the leveled-list selector sees it: its type byte and
/// the embedded list field the selector can point at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeveledListFormView {
    /// The form's type byte.
    pub form_type: u8,
    /// The embedded list field.
    pub list_field: u32,
}

/// Select a form's embedded leveled list: form types 0x2c, 0x2d,
/// 0x34 and 0x4c yield a reference to the form's embedded list
/// field; every other type, and a missing form, yields nothing.
pub fn leveled_list_field(form: Option<&mut LeveledListFormView>) -> Option<&mut u32> {
    let form = form?;
    match form.form_type {
        0x2c | 0x2d | 0x34 | 0x4c => Some(&mut form.list_field),
        _ => None,
    }
}
#[cfg(test)]
mod resolve_tests {
    use super::*;
    use std::cell::RefCell;

    struct StubFile {
        own: u8,
    }

    impl FormFileView for StubFile {
        fn master_file_index(&self, _index: u32) -> Option<u8> {
            None
        }
        fn own_file_index(&self) -> u8 {
            self.own
        }
    }

    struct StubContext {
        file: Option<StubFile>,
        name: Option<&'static str>,
        id: u32,
    }

    impl ModifierResolveContext for StubContext {
        fn last_file(&self) -> Option<&dyn FormFileView> {
            self.file.as_ref().map(|file| file as &dyn FormFileView)
        }
        fn editor_name(&self) -> Option<&str> {
            self.name
        }
        fn form_id(&self) -> u32 {
            self.id
        }
    }

    fn holder_with_id(id: u32) -> ImageSpaceModifierHolder {
        ImageSpaceModifierHolder {
            modifier: Some(ImageSpaceModifierObject {
                token: id,
                stored_value: 0,
            }),
        }
    }

    #[test]
    fn resolve_modifier_fixes_up_id_and_stores_result() {
        let mut holder = holder_with_id(0x0200_1234);
        let context = StubContext {
            file: Some(StubFile { own: 3 }),
            name: None,
            id: 9,
        };
        let seen = RefCell::new(0u32);
        holder.resolve_modifier(
            Some(&context),
            |id| {
                *seen.borrow_mut() = id;
                Some(ImageSpaceModifierObject {
                    token: 4242,
                    stored_value: 1,
                })
            },
            |_| panic!("no failure expected"),
        );
        assert_eq!(*seen.borrow(), 0x0300_1234);
        assert_eq!(holder.modifier.unwrap().token, 4242);
    }

    #[test]
    fn resolve_modifier_reports_each_failure_shape() {
        let mut reports: Vec<ModifierResolveFailure> = Vec::new();

        let mut holder = holder_with_id(77);
        holder.resolve_modifier(None, |_| None, |failure| reports.push(failure));

        let context = StubContext {
            file: None,
            name: None,
            id: 55,
        };
        let mut holder = holder_with_id(78);
        holder.resolve_modifier(Some(&context), |_| None, |failure| reports.push(failure));

        let context = StubContext {
            file: None,
            name: Some("OwnerName"),
            id: 56,
        };
        let mut holder = holder_with_id(79);
        holder.resolve_modifier(Some(&context), |_| None, |failure| reports.push(failure));

        assert_eq!(
            reports,
            [
                ModifierResolveFailure::UnknownOwner { form_id: 77 },
                ModifierResolveFailure::OwnerFormId {
                    form_id: 78,
                    owner_id: 55,
                },
                ModifierResolveFailure::OwnerName {
                    form_id: 79,
                    owner_name: "OwnerName".to_string(),
                },
            ]
        );
    }

    #[test]
    fn resolve_modifier_without_modifier_does_nothing() {
        let mut holder = ImageSpaceModifierHolder::empty();
        holder.resolve_modifier(None, |_| panic!("no lookup expected"), |_| {
            panic!("no report expected")
        });
        assert!(holder.modifier.is_none());
    }
}

