//! Part 06: next canon bodies in size order.

// ---------------------------------------------------------------------------
// 0x005352d0 (canon 33658-33933): apply a visual effect. The applied
// definition and duration (initialised -1.0f) are extracted (failure
// -> false). A missing reference becomes the player. When the cell
// check fails the function returns true at once. When the reference
// check (slot 116) fails: the direction vector starts as a copy of
// the reference rotation and is set to (-sin(-z), cos(-z), 0.0f) with
// the float helpers ((float)sin / (float)cos of the promoted value);
// the position instance is created with the cell (read again), 1.0f,
// the definition's model object (a missing definition traps, as in
// canon), the direction, the angles vector, 1.0f, 7, 0, and named
// with the hit-effect name; the applied line prints when debugging.
// Otherwise an effect is created only when a definition exists and
// its model count is positive; a valid effect is queued and prints
// the applied line, anything else is deleted and prints the failed
// line. String contents read from the binary.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn apply_visual_effect(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut f32) -> bool,
    reference: Option<usize>,
    player: usize,
    cell_of: &mut dyn FnMut(usize) -> Option<usize>,
    cell_check: &mut dyn FnMut(Option<usize>, bool) -> bool,
    reference_check: &mut dyn FnMut(usize) -> bool,
    rotation_of: &mut dyn FnMut(usize) -> [f32; 3],
    angles_of: &mut dyn FnMut(usize) -> [f32; 3],
    model_object: &mut dyn FnMut(usize) -> usize,
    model_count: &mut dyn FnMut(usize) -> u32,
    create_position: &mut dyn FnMut(Option<usize>, f32, usize, [f32; 3], [f32; 3], f32, i32, i32) -> usize,
    set_instance_name: &mut dyn FnMut(usize, &str),
    create_effect: &mut dyn FnMut(usize, usize, f32) -> usize,
    effect_valid: &mut dyn FnMut(usize) -> bool,
    queue_effect: &mut dyn FnMut(usize),
    delete_effect: &mut dyn FnMut(usize),
    print_enabled: bool,
    name_of: &mut dyn FnMut(usize) -> Option<String>,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut applied: Option<usize> = None;
    let mut duration = -1.0f32;
    if !extract(&mut applied, &mut duration) {
        return false;
    }
    let reference_id = reference.unwrap_or(player);
    let cell = cell_of(reference_id);
    if !cell_check(cell, false) {
        return true;
    }
    if !reference_check(reference_id) {
        let mut direction = rotation_of(reference_id);
        let angles = angles_of(reference_id);
        direction = [
            -((-(direction[2] as f64)).sin() as f32),
            ((-(direction[2] as f64)).cos() as f32),
            0.0,
        ];
        let definition = applied.expect("canon dereferences the applied definition");
        let model = model_object(definition);
        let cell_again = cell_of(reference_id);
        let position = create_position(cell_again, 1.0, model, direction, angles, 1.0, 7, 0);
        set_instance_name(position, "SpecialIdle_HitEffect");
        if print_enabled {
            match name_of(reference_id) {
                Some(name) => print_line(format!("Visual effect has been applied to {}", name)),
                None => print_line("Visual effect has been applied to reference".to_string()),
            }
        }
        return true;
    }
    let mut effect: Option<usize> = None;
    if let Some(definition) = applied {
        if model_count(definition) > 0 {
            let model = model_object(definition);
            effect = Some(create_effect(reference_id, model, duration));
        }
    }
    match effect {
        Some(effect_id) if effect_valid(effect_id) => {
            queue_effect(effect_id);
            if print_enabled {
                match name_of(reference_id) {
                    Some(name) => print_line(format!("Visual effect has been applied to {}", name)),
                    None => print_line("Visual effect has been applied to reference".to_string()),
                }
            }
        }
        other => {
            if let Some(effect_id) = other {
                delete_effect(effect_id);
            }
            if print_enabled {
                match name_of(reference_id) {
                    Some(name) => print_line(format!("Visual effect initialization failed for {}", name)),
                    None => print_line("Visual effect initialization failed for reference".to_string()),
                }
            }
        }
    }
    true
}

// ---------------------------------------------------------------------------
// 0x00535100 (canon 21927-22203): apply a shader effect. The shader
// and duration (initialised -1.0f) are extracted (failure -> false).
// A missing object becomes the player. When the form check (form at
// offset 0x3c, flag 0) passes and a node exists: the memory context
// is pushed (saving the thread value, setting 0x32) for the rest of
// the block; the effect is created; a valid effect is queued and
// prints the applied line, an invalid one is destroyed (true) and
// prints the failed line; the context is restored at block end.
// ---------------------------------------------------------------------------

#[allow(clippy::too_many_arguments)]
pub fn apply_shader_effect(
    extract: &mut dyn FnMut(&mut Option<usize>, &mut f32) -> bool,
    object: Option<usize>,
    player: usize,
    form_of: &mut dyn FnMut(usize) -> Option<usize>,
    form_check: &mut dyn FnMut(Option<usize>, i32) -> bool,
    node_of: &mut dyn FnMut(usize) -> Option<usize>,
    push_context: &mut dyn FnMut(i32) -> i32,
    pop_context: &mut dyn FnMut(i32),
    create_effect: &mut dyn FnMut(usize, Option<usize>, f32) -> usize,
    effect_valid: &mut dyn FnMut(usize) -> bool,
    queue_effect: &mut dyn FnMut(usize),
    destroy_effect: &mut dyn FnMut(usize, bool),
    print_enabled: bool,
    name_of: &mut dyn FnMut(usize) -> Option<String>,
    print_line: &mut dyn FnMut(String),
) -> bool {
    let mut shader: Option<usize> = None;
    let mut duration = -1.0f32;
    if !extract(&mut shader, &mut duration) {
        return false;
    }
    let object_id = object.unwrap_or(player);
    let form = form_of(object_id);
    if form_check(form, 0) && node_of(object_id).is_some() {
        let saved = push_context(0x32);
        let effect = create_effect(object_id, shader, duration);
        if effect_valid(effect) {
            queue_effect(effect);
            if print_enabled {
                if name_of(object_id).is_some() {
                    let name = name_of(object_id)
                        .expect("canon re-reads the name getter for the print argument");
                    print_line(format!("Shader effect has been applied to {}", name));
                } else {
                    print_line("Shader effect has been applied to reference".to_string());
                }
            }
        } else {
            destroy_effect(effect, true);
            if print_enabled {
                if name_of(object_id).is_some() {
                    let name = name_of(object_id)
                        .expect("canon re-reads the name getter for the print argument");
                    print_line(format!("Shader effect initialization failed for {}", name));
                } else {
                    print_line("Shader effect initialization failed for reference".to_string());
                }
            }
        }
        pop_context(saved);
    }
    true
}
