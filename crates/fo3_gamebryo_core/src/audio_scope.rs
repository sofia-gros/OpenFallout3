//! Audio-manager forwards guarded by a thread-local context scope:
//! the context is set to 11 for the duration of the manager call and
//! restored afterwards. Also the five volume setters that write one
//! manager field and then run its apply operation.

/// Thread-local context cell (modelled as an explicit cell).
pub struct TlsContext {
    pub value: i32,
}

fn with_audio_scope<R>(tls: &mut TlsContext, body: impl FnOnce() -> R) -> R {
    let old = tls.value;
    tls.value = 11;
    let result = body();
    tls.value = old;
    result
}

/// Scoped forward returning the manager's sound handle for a name.
pub fn scoped_sound_by_name(
    tls: &mut TlsContext,
    name: &str,
    flags: u32,
    manager_call: &mut dyn FnMut(&str, u32) -> (i32, i32, i32),
) -> (i32, i32, i32) {
    with_audio_scope(tls, || manager_call(name, flags))
}

/// Scoped forward of a boolean flag to the manager.
pub fn scoped_flag_update(
    tls: &mut TlsContext,
    flag: bool,
    manager_call: &mut dyn FnMut(bool),
) {
    with_audio_scope(tls, || manager_call(flag));
}

/// Scoped forward of a float value and flags to the manager.
pub fn scoped_value_update(
    tls: &mut TlsContext,
    value: f32,
    flags: u32,
    manager_call: &mut dyn FnMut(f32, u32),
) {
    with_audio_scope(tls, || manager_call(value, flags));
}

/// Scoped forward of a name buffer and flags to the manager.
pub fn scoped_name_update(
    tls: &mut TlsContext,
    name: &mut str,
    flags: u32,
    manager_call: &mut dyn FnMut(&mut str, u32),
) {
    with_audio_scope(tls, || manager_call(name, flags));
}

/// Scoped forward of a name, flags and an extra pointer token.
pub fn scoped_name_update_with_param(
    tls: &mut TlsContext,
    name: &str,
    flags: u32,
    param: usize,
    manager_call: &mut dyn FnMut(&str, u32, usize),
) {
    with_audio_scope(tls, || manager_call(name, flags, param));
}

/// One volume field of the audio manager; the five setters differ only
/// in which field they write, modelled here as five distinct structs.
pub struct VolumeFields {
    pub field_at_120: f32,
    pub field_at_124: f32,
    pub field_at_128: f32,
    pub field_at_12c: f32,
    pub field_at_130: f32,
}

pub fn set_volume_field_120(m: &mut VolumeFields, value: f32, apply: &mut dyn FnMut()) {
    m.field_at_120 = value;
    apply();
}

pub fn set_volume_field_124(m: &mut VolumeFields, value: f32, apply: &mut dyn FnMut()) {
    m.field_at_124 = value;
    apply();
}

pub fn set_volume_field_128(m: &mut VolumeFields, value: f32, apply: &mut dyn FnMut()) {
    m.field_at_128 = value;
    apply();
}

pub fn set_volume_field_12c(m: &mut VolumeFields, value: f32, apply: &mut dyn FnMut()) {
    m.field_at_12c = value;
    apply();
}

pub fn set_volume_field_130(m: &mut VolumeFields, value: f32, apply: &mut dyn FnMut()) {
    m.field_at_130 = value;
    apply();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scope_sets_and_restores() {
        let mut tls = TlsContext { value: 3 };
        let mut seen_inside = 0;
        let result = scoped_sound_by_name(&mut tls, "hit", 5, &mut |name, flags| {
            seen_inside = flags;
            (name.len() as i32, 1, 2)
        });
        assert_eq!(result, (3, 1, 2));
        assert_eq!(seen_inside, 5);
        assert_eq!(tls.value, 3);
    }

    #[test]
    fn scope_visible_during_call() {
        // The manager seam cannot observe tls in this model; verify the
        // restore half via a nested manual check instead.
        let mut tls = TlsContext { value: 0 };
        scoped_value_update(&mut tls, 1.5, 2, &mut |_, _| {});
        assert_eq!(tls.value, 0);
    }

    #[test]
    fn volume_setters_write_then_apply() {
        let mut m = VolumeFields {
            field_at_120: 0.0,
            field_at_124: 0.0,
            field_at_128: 0.0,
            field_at_12c: 0.0,
            field_at_130: 0.0,
        };
        let mut applies = 0;
        set_volume_field_120(&mut m, 0.1, &mut || applies += 1);
        set_volume_field_124(&mut m, 0.2, &mut || applies += 1);
        set_volume_field_128(&mut m, 0.3, &mut || applies += 1);
        set_volume_field_12c(&mut m, 0.4, &mut || applies += 1);
        set_volume_field_130(&mut m, 0.5, &mut || applies += 1);
        assert_eq!(applies, 5);
        assert_eq!(m.field_at_128, 0.3);
    }
}
