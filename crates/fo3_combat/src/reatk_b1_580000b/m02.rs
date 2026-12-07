//! Keyframe / face-animation updates (addresses in MAPPING.md).
//! Virtual calls and callees are event-log seams; nothing is invented.

/// Quantity frame shared shape: type, validity and per-index quantities.
pub struct BlendFrame {
    pub ty: u32,
    pub valid: bool,
    pub quantities: Vec<f32>,
}
/// Set-quantity semantics shared by the frame types: in range and
/// different value -> store and report true.
pub fn set_quantity(frame: &mut BlendFrame, index: usize, value: f32) -> bool {
    if index < frame.quantities.len() && frame.quantities[index] != value {
        frame.quantities[index] = value;
        return true;
    }
    false
}

/// 0058a410: blend two frames into this one with the weight clamped to
/// [0,1]. Self-aliasing sources are copied first (copy events logged;
/// the copy is a snapshot of this frame, as in the body). `same_source`
/// is the pointer-equality seam for the two sources.
pub fn blend_frames(dest: &mut BlendFrame, left: Option<BlendFrame>, right: Option<BlendFrame>, same_source: bool, left_is_self: bool, right_is_self: bool, weight: f32, log: &mut Vec<String>) -> bool {
    let left_v = left.filter(|f| f.valid);
    let right_v = right.filter(|f| f.valid);
    let mut result = false;
    if left_v.is_none() || right_v.is_none() || same_source {
        return false;
    }
    let mut left = left_v.unwrap();
    let mut right = right_v.unwrap();
    if left.ty != right.ty {
        return false;
    }
    if left_is_self {
        left = BlendFrame { ty: dest.ty, valid: dest.valid, quantities: dest.quantities.clone() };
        log.push("copy_left".to_string());
    } else if right_is_self {
        right = BlendFrame { ty: dest.ty, valid: dest.valid, quantities: dest.quantities.clone() };
        log.push("copy_right".to_string());
    }
    let blend = if weight < 0.0 { 0.0 } else if weight > 1.0 { 1.0 } else { weight };
    // The body computes the max count here; it has no further effect.
    let _maximum = left.quantities.len().max(right.quantities.len());
    dest.ty = left.ty;
    for index in 0..dest.quantities.len() {
        let left_in = index < left.quantities.len();
        let right_in = index < right.quantities.len();
        if blend == 0.0 || !right_in {
            if left_in {
                result = set_quantity(dest, index, left.quantities[index]);
            }
        } else if blend == 1.0 || !left_in {
            if right_in {
                result = set_quantity(dest, index, right.quantities[index]);
            }
        } else if left_in && right_in {
            // Canon: left * (1.0 - blend) + blend * right — the complement
            // is a double subtraction, blend * right a float product, and
            // the sum is formed in double, narrowed for the callee.
            let v = (left.quantities[index] as f64 * (1.0 - blend as f64)
                + (blend * right.quantities[index]) as f64) as f32;
            result = set_quantity(dest, index, v);
        }
    }
    result
}

/// Quantity frame with the fixed channel count used by the expression
/// animation (type/time fields have no effect on this lane's traces).
pub struct QuantFrame {
    pub quantities: Vec<f32>,
}
impl QuantFrame {
    pub fn new(count: usize) -> Self { QuantFrame { quantities: vec![0.0; count] } }
    pub fn set(&mut self, index: usize, value: f32) -> bool {
        if index < self.quantities.len() && self.quantities[index] != value {
            self.quantities[index] = value;
            return true;
        }
        false
    }
}
/// Expression animation state: optional target frame plus current frame.
pub struct ExprAnim {
    pub target: Option<QuantFrame>,
    pub current: QuantFrame,
}
/// 00586e80: validate, ensure the target frame exists, then set one
/// expression quantity and refresh when the current frame differs.
/// `current_matches` is the frame-compare virtual seam.
pub fn set_expression_quantity(anim: &mut ExprAnim, expression: i32, quantity: f32, current_matches: &dyn Fn(&QuantFrame, &QuantFrame) -> bool, log: &mut Vec<String>) {
    if expression < -1 || expression > 15 || quantity < 0.0 || quantity > 1.0 {
        return;
    }
    if anim.target.is_some() {
        log.push("mark_target(true)".to_string());
    } else {
        anim.target = Some(QuantFrame::new(15));
        log.push("create_target(1,15)".to_string());
        log.push("init_target".to_string());
    }
    if expression == -1 || quantity == 0.0 {
        return;
    }
    anim.target.as_mut().unwrap().set(expression as usize, quantity);
    if !current_matches(&anim.current, anim.target.as_ref().unwrap()) {
        log.push("refresh".to_string());
    }
}

/// Single-channel keyframe produced by the push below.
pub struct SingleKeyframe {
    pub quantities: Vec<f32>,
}
/// 00586a40: build a (type 3, 1 channel) keyframe, set its time and
/// quantity, and attach it — unless the owner is dead, the quantities
/// are null, or the time is negative (the keyframe is then dropped,
/// reported as None).
pub fn push_single_keyframe(dead: bool, quantities: Option<&[f32]>, time: f32, log: &mut Vec<String>) -> Option<SingleKeyframe> {
    log.push("create_keyframe(3,1)".to_string());
    let mut keyframe = SingleKeyframe { quantities: vec![0.0; 1] };
    if dead || quantities.is_none() || time < 0.0 {
        return None;
    }
    let quantities = quantities.unwrap();
    log.push(format!("set_time({})", time));
    for i in 0..1 {
        if keyframe.quantities[i] != quantities[i] {
            keyframe.quantities[i] = quantities[i];
        }
    }
    log.push("attach".to_string());
    Some(keyframe)
}

/// 00586130: reset the four face channels in body order (expression,
/// modifier, phoneme, custom). All virtual calls are event-log seams;
/// `fill` is the modifier-array fill callee seam used on the death path
/// (the array is uninitialised in the body until that callee writes it;
/// the draft zero-initialises it before the seam call).
#[allow(clippy::too_many_arguments)]
pub fn face_reset(time: f32, exp: bool, phon: bool, mod_: bool, cust: bool, death: bool, fill: &mut dyn FnMut(&mut [f32; 17], i32, i32), log: &mut Vec<String>) {
    log.push(format!("begin({},{},{},{})", exp, phon, mod_, cust));
    if exp {
        log.push("expr_set_time(0)".to_string());
        if time > 0.0 {
            log.push("expr_apply(-1,1)".to_string());
        } else {
            log.push("expr_reset(1)".to_string());
        }
    }
    if mod_ {
        log.push("mod_set_time(0)".to_string());
        if time > 0.0 {
            if death {
                let mut pmods = [0.0f32; 17];
                fill(&mut pmods, 17, 1);
                pmods[0] = 1.0;
                pmods[1] = 1.0;
                let items: Vec<String> = pmods.iter().map(|v| format!("{}", v)).collect();
                log.push(format!("mod_apply([{}],{})", items.join(","), time));
            } else {
                log.push(format!("mod_fade(2,{},1)", time));
            }
        } else {
            log.push("mod_reset(1)".to_string());
            if death {
                log.push("mod_set(0,1)".to_string());
                log.push("mod_set(1,1)".to_string());
            }
        }
    }
    if phon {
        log.push("phon_set_time(0)".to_string());
        if time > 0.0 {
            log.push(format!("phon_fade(0,{},1)", time));
        } else {
            log.push("phon_reset(1)".to_string());
        }
    }
    if cust {
        log.push("cust_set_time(0)".to_string());
        if time > 0.0 {
            log.push(format!("cust_fade(3,{},1)", time));
        } else {
            log.push("cust_reset(1)".to_string());
        }
    }
}

/// 00586310: same reset shape as 00586130 but on the animation-data
/// object: one begin-update call, then per selected channel a time reset
/// and either a morph application (time > 0) or a reset.
pub fn anim_data_reset(time: f32, expression: bool, phoneme: bool, modifier: bool, custom: bool, log: &mut Vec<String>) {
    log.push(format!("begin_update({},{},{},{})", expression, phoneme, modifier, custom));
    if expression {
        log.push("expr_set_time(0)".to_string());
        if time > 0.0 {
            log.push(format!("expr_morph(EXPRESSION,{},true)", time));
        } else {
            log.push("expr_reset(true)".to_string());
        }
    }
    if modifier {
        log.push("mod_set_time(0)".to_string());
        if time > 0.0 {
            log.push(format!("mod_morph(MODIFIER,{},true)", time));
        } else {
            log.push("mod_reset(true)".to_string());
        }
    }
    if phoneme {
        log.push("phon_set_time(0)".to_string());
        if time > 0.0 {
            log.push(format!("phon_morph(PHONEME,{},true)", time));
        } else {
            log.push("phon_reset(true)".to_string());
        }
    }
    if custom {
        log.push("cust_set_time(0)".to_string());
        if time > 0.0 {
            log.push(format!("cust_morph(CUSTOM,{},true)", time));
        } else {
            log.push("cust_reset(true)".to_string());
        }
    }
}

/// Animation state for the locked update: four quantity frames and the
/// lock's recursion count (release decrements; reaching zero clears the
/// owner, which the draft records only as the release event).
pub struct LockedAnim {
    pub expression: QuantFrame,
    pub modifier: QuantFrame,
    pub phoneme: QuantFrame,
    pub custom: QuantFrame,
    pub lock_count: i32,
}
impl LockedAnim {
    pub fn new(count: usize) -> Self {
        LockedAnim {
            expression: QuantFrame::new(count),
            modifier: QuantFrame::new(count),
            phoneme: QuantFrame::new(count),
            custom: QuantFrame::new(count),
            lock_count: 0,
        }
    }
}
/// 00585fb0: acquire the lock, run both update passes, and on zero time
/// zero+mark each selected channel (death also sets modifier channels
/// 0 and 1), then release.
#[allow(clippy::too_many_arguments)]
pub fn anim_update_locked(anim: &mut LockedAnim, t: f32, expr: bool, phon: bool, mod_: bool, cust: bool, death: bool, log: &mut Vec<String>) {
    anim.lock_count += 1;
    log.push("lock_acquire(0)".to_string());
    log.push(format!("first({},{},{},{},{},{})", t, expr, phon, mod_, cust, death));
    log.push(format!("second({},{},{},{},{})", t, expr, phon, mod_, cust));
    if t == 0.0 {
        if expr {
            log.push("expr_zero(0)".to_string());
            log.push("expr_mark(true)".to_string());
        }
        if mod_ {
            log.push("mod_zero(0)".to_string());
            log.push("mod_mark(true)".to_string());
            if death {
                anim.modifier.set(0, 1.0);
                anim.modifier.set(1, 1.0);
            }
        }
        if phon {
            log.push("phon_zero(0)".to_string());
            log.push("phon_mark(true)".to_string());
        }
        if cust {
            log.push("cust_zero(0)".to_string());
            log.push("cust_mark(true)".to_string());
        }
    }
    anim.lock_count -= 1;
    log.push("lock_release".to_string());
}
