// ---------- 0x005a4390 ----------
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct FormFields {
    pub f20: u8,
    pub f1c: i32,
    pub f22: u16,
    pub f24: u16,
}

pub struct DifferSeams {
    pub cast_ok: bool,
    pub base_equal: bool,
    pub cmp34: Box<dyn Fn(bool, bool) -> bool>,
    pub cmp2c: Box<dyn Fn(bool, bool) -> bool>,
    pub cmp_tag_getter: Box<dyn Fn(bool, bool) -> bool>,
    pub cmp30: Box<dyn Fn(bool, bool) -> bool>,
    pub cmp38: Box<dyn Fn() -> bool>,
    pub cmp40: Box<dyn Fn() -> bool>,
    pub cmp48: Box<dyn Fn(bool, bool) -> bool>,
    pub cmp28: Box<dyn Fn() -> bool>,
    pub cmp_m: Box<dyn Fn(u8) -> bool>,
}

pub struct DifferInput {
    pub fields: FormFields,
    pub has34: bool,
    pub has2c: bool,
    pub has_tag: bool,
    pub has30: bool,
    pub has48: bool,
    pub has28: bool,
}

pub fn form_differs(me: &DifferInput, other: &DifferInput, s: &DifferSeams) -> bool {
    if !s.cast_ok {
        return true;
    }
    if s.base_equal {
        return true;
    }
    if me.fields.f20 != other.fields.f20 {
        return true;
    }
    if me.fields.f1c != other.fields.f1c {
        return true;
    }
    if me.fields.f22 != other.fields.f22 {
        return true;
    }
    if me.fields.f24 != other.fields.f24 {
        return true;
    }
    if me.has34 {
        if (s.cmp34)(true, other.has34) {
            return true;
        }
    } else if other.has34 {
        return true;
    }
    if me.has2c {
        if (s.cmp2c)(true, other.has2c) {
            return true;
        }
    } else if other.has2c {
        return true;
    }
    if me.has_tag {
        if (s.cmp_tag_getter)(true, other.has_tag) {
            return true;
        }
    } else if other.has_tag {
        return true;
    }
    if me.has30 {
        if (s.cmp30)(true, other.has30) {
            return true;
        }
    } else if other.has30 {
        return true;
    }
    // Embedded records: getters never null in canon.
    if (s.cmp38)() {
        return true;
    }
    if (s.cmp40)() {
        return true;
    }
    if me.has48 {
        if (s.cmp48)(true, other.has48) {
            return true;
        }
    } else if other.has48 {
        return true;
    }
    if me.has28 && other.has28 {
        if (s.cmp28)() {
            return true;
        }
    } else if me.has28 || other.has28 {
        return true;
    }
    if (s.cmp_m)(0) {
        return true;
    }
    if (s.cmp_m)(1) {
        return true;
    }
    (s.cmp_m)(2)
}
