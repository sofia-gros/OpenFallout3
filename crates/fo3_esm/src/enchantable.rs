//! Enchantable-form component: the enchantment carried by an
//! enchantable form, together with its enchant amount and casting
//! type, and the component's copy, comparison and resolve behaviour.
//!
//! The component's fields are plain data. The form registry, ID
//! fixup and diagnostics side of the resolve is reached through the
//! small host trait below, so the element-level behaviour of the
//! original component is preserved without depending on those
//! subsystems being ported first.

/// An enchantable-form component: an enchantment (a form ID before
/// resolution, the resolved enchantment form afterwards), an enchant
/// amount and a casting type, in stored order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnchantableForm {
    /// Enchantment form ID before resolution, resolved enchantment
    /// form token afterwards.
    pub enchantment: u32,
    /// Enchant amount (a stored word).
    pub enchant_amount: u16,
    /// Casting type.
    pub casting_type: u32,
}

/// Another enchantable-form component as the copy reads it: the
/// stored fields, with the casting type already read through the
/// source's own casting-type getter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnchantableSource {
    /// Source enchantment field.
    pub enchantment: u32,
    /// Source enchant amount word.
    pub enchant_amount: u16,
    /// Source casting type, through its getter.
    pub casting_type: u32,
}

impl EnchantableForm {
    /// Copy another enchantable-form component into this one: the
    /// enchantment and the enchant amount are copied from the source,
    /// and the casting type is taken through the source's own
    /// casting-type getter. When the other component is not an
    /// enchantable form, nothing is copied.
    pub fn copy_from_component(&mut self, other: Option<&EnchantableSource>) {
        let Some(other) = other else {
            return;
        };
        self.enchantment = other.enchantment;
        self.enchant_amount = other.enchant_amount;
        self.casting_type = other.casting_type;
    }

    /// Whether this component differs from another enchantable-form
    /// component: a missing other component (not an enchantable form)
    /// always differs; otherwise the enchantment fields must match,
    /// and the result is whether the enchant amount words differ.
    /// The casting type is not compared.
    pub fn differs_from(&self, other: Option<&EnchantableForm>) -> bool {
        let Some(other) = other else {
            return true;
        };
        if self.enchantment != other.enchantment {
            return true;
        }
        self.enchant_amount != other.enchant_amount
    }

    /// Resolve this component's enchantment against an owning form:
    /// when an enchantment is stored, its form ID is fixed up through
    /// the owner's file source (only when there is an owner), the
    /// fixed-up ID is looked up in the form registry and cast to an
    /// enchantment form, and the result replaces the stored field. A
    /// failed resolution reports the unable-to-find-enchanting
    /// diagnostic for the owner — by name when the owner has one, by
    /// the owner's own form ID when it does not, and as an unknown
    /// owner when there is no owner. Afterwards, when an enchantment
    /// resolved and there is an owner, the enchantment's own validity
    /// test for the owner runs; an invalid enchantment reports the
    /// invalid-effect diagnostic and the stored enchantment is
    /// cleared.
    pub fn resolve(&mut self, owner: Option<u32>, host: &mut dyn EnchantableResolveHost) {
        if self.enchantment == 0 {
            return;
        }
        let mut form_id = self.enchantment;
        if let Some(owner) = owner {
            let source = host.owner_source(owner);
            host.fixup_form_id(&mut form_id, source);
        }
        self.enchantment = host.lookup_enchantment(form_id);
        if self.enchantment == 0 {
            match owner {
                None => host.report(format!(
                    "MASTERFILE: Unable to find enchanting ({form_id:08X}) on unknown owner."
                )),
                Some(owner) if host.owner_has_name(owner) => {
                    let name = host.owner_name(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find enchanting ({form_id:08X}) on owner object \"{name}\"."
                    ));
                }
                Some(owner) => {
                    let owner_id = host.owner_form_id(owner);
                    host.report(format!(
                        "MASTERFILE: Unable to find enchanting ({form_id:08X}) on owner object ({owner_id:08X})."
                    ));
                }
            }
        }
        if self.enchantment != 0 {
            if let Some(owner) = owner {
                if !host.enchantment_is_valid_for_owner(self.enchantment, owner) {
                    let enchantment_id = host.form_id_of(self.enchantment);
                    let enchantment_name = host.form_name(self.enchantment);
                    let owner_id = host.owner_form_id(owner);
                    let owner_name = host.owner_name(owner);
                    host.report(format!(
                        "MASTERFILE: Enchanting ({enchantment_id:08X}) '{enchantment_name}' has invalid effect trigger type or effect for object ({owner_id:08X}) '{owner_name}'."
                    ));
                    self.enchantment = 0;
                }
            }
        }
    }
}

/// The form registry, ID fixup and diagnostics side of the
/// enchantable component's resolve.
pub trait EnchantableResolveHost {
    /// The file source of an owning form (its own source getter,
    /// called with the "any file" selector).
    fn owner_source(&mut self, owner: u32) -> u32;
    /// Fix a form ID up against a file source, in place.
    fn fixup_form_id(&mut self, form_id: &mut u32, source: u32);
    /// Look a form ID up in the form registry and cast it to an
    /// enchantment form; zero when there is no such form or the cast
    /// fails.
    fn lookup_enchantment(&mut self, form_id: u32) -> u32;
    /// Whether an owning form has a name (its own has-name test).
    fn owner_has_name(&mut self, owner: u32) -> bool;
    /// An owning form's name (its own name getter).
    fn owner_name(&mut self, owner: u32) -> String;
    /// An owning form's own form ID.
    fn owner_form_id(&mut self, owner: u32) -> u32;
    /// A form's stored form ID.
    fn form_id_of(&mut self, form: u32) -> u32;
    /// A form's name (its own name getter).
    fn form_name(&mut self, form: u32) -> String;
    /// Whether an enchantment is valid for an owning form (the
    /// enchantment's own validity entry point, called with the
    /// owner).
    fn enchantment_is_valid_for_owner(&mut self, enchantment: u32, owner: u32) -> bool;
    /// Hand a fully formatted diagnostic message to the diagnostics
    /// sink.
    fn report(&mut self, message: String);
}
