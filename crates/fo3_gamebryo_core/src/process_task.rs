// Group H3: task and idle bodies 0x0072e6e0, 0x0072b790, 0x0072b630.
// Derivations: MAPPING.md sections 2.5, 2.14, 2.15.
// Named-seam tags (MAPPING section 3): 1=SetTask 2=ClearTask 3=IsActor
// 4=IsBusy 5=GetAngle 6=RefCounterValue 7=AltCounterValue 8=IsReady
// 48=GetAnimation 49=SetFlags 50=IsReady2 51=IsActive 52=Get3D
// 53=GetPackage 54=GetAnim 55=GetStateFlag 56=SetStateFlag 57=BoundRadius
// 58=GetAction 59=IsBusy2 60=Play 61=SetTimer.

use crate::process_model::{seam_call, Obj, Seam};
use crate::process_named_seams::tagged;

/// Global reads for 0x0072e6e0 supplied by the caller.
pub struct TaskInputs {
    pub player_token: i64,
    pub frame_delta: i64,     // global delta subtracted from the task timer word
    pub angle_const: f32,     // global angle constant added to the facing angle
    pub threshold_const: f32, // global factor for the counter threshold product
    pub source_pos: [i64; 3], // position tokens (vector math lives in seam 0x004229a0)
    pub dest_pos: [i64; 3],
    /// Type word of the active task returned by the list call on `other`
    /// (-1 when the list call returns null).
    pub active_type: i64,
}

/// 0x0072e6e0: task update (MAPPING 2.5). `proc` is the process object
/// (self), `other` the partner process, `task` the task object; source and
/// dest are the task's endpoints when present. Object identity tokens are
/// the word at byte offset 0 of each Obj.
pub fn task_update(
    seam: Seam,
    proc: &mut Obj,
    other: &mut Obj,
    task: &mut Obj,
    source: Option<&mut Obj>,
    dest: Option<&mut Obj>,
    inputs: &TaskInputs,
) {
    if task.word(0x20) != 0x1c {
        tagged(seam, other, 1, &[-2]); // SetTask(other, -2)
        return;
    }
    let active = seam_call(seam, 0x0040bdd0, other, &[]);
    if active != 0 && inputs.active_type == 0xf {
        seam_call(seam, 0x0040be50, other, &[1]);
    }
    let (mut source, mut dest) = (source, dest);
    if source.is_none() || dest.is_none() {
        tagged(seam, other, 2, &[]); // ClearTask
        return;
    }
    let s = source.as_deref_mut().unwrap();
    let d = dest.as_deref_mut().unwrap();
    if s.word(0x60) == 0 || d.word(0x60) == 0 {
        tagged(seam, other, 2, &[]);
        return;
    }
    let source_is_player = s.word(0) as i64 == inputs.player_token;
    let dest_is_player = d.word(0) as i64 == inputs.player_token;
    if dest_is_player && !source_is_player {
        let dm = seam_call(seam, 0x00766020, d, &[]);
        let sm = seam_call(seam, 0x00766020, s, &[]);
        if dm != task.word(0) as i64 || sm != task.word(0) as i64 {
            tagged(seam, other, 2, &[]);
            return;
        }
    }
    if s.byte(0x79) != 0 {
        tagged(seam, s, 1, &[2]); // SetTask(source, 2) on source's word(0x60) target, modelled on s
    }
    if task.word(0xa4) == 0 {
        let value = seam_call(seam, 0x005a3ca0, task, &[]);
        if !source_is_player && !dest_is_player {
            // base derivation: base=source; if byte(0x79): base=word(0x64)
            // target whose form call 0x004a7c60 may replace it once more.
            let mut base_token = s.word(0) as i64;
            if s.byte(0x79) != 0 {
                base_token = s.word(0x64) as i64;
                let form_token = base_token; // form = word(0x1c) of the word(0x64) object, modelled by token
                let r = seam_call(seam, 0x004a7c60, s, &[form_token]);
                if r != 0 {
                    base_token = r;
                }
            }
            let created = seam_call(seam, 0x006c6550, task, &[d.word(0) as i64, base_token, value]);
            task.set_word(0xa4, created as u32);
        }
    }
    if ((task.word(0x1c) >> 20) & 1) == 0 {
        // source side facing block
        if tagged(seam, s, 3, &[]) != 0
            && seam_call(seam, 0x005a3cc0, task, &[]) == 0
            && tagged(seam, s, 4, &[]) == 0
            && s.word(0) != other.word(0)
        {
            let delta = seam_call(seam, 0x004229a0, d, &inputs.source_pos);
            let angle = seam_call(seam, 0x00477b20, d, &[delta]);
            let facing = tagged(seam, d, 5, &[0]) as f32;
            seam_call(seam, 0x004759f0, d, &[(facing + inputs.angle_const).to_bits() as i64, angle, 0]);
            tagged(seam, proc, 6, &[]);
            if (seam_call(seam, 0x006f58b0, s, &[]) & 0x30) != 0 {
                tagged(seam, proc, 7, &[]);
            }
            seam_call(seam, 0x00703430, s, &[inputs.dest_pos[0], 0]);
        }
        // dest side facing block
        if tagged(seam, d, 3, &[]) != 0
            && tagged(seam, d, 4, &[]) == 0
            && d.word(0) != s.word(0)
            && (seam_call(seam, 0x006f58b0, d, &[]) & 0x30) == 0
        {
            let delta = seam_call(seam, 0x004229a0, s, &inputs.dest_pos);
            let angle = seam_call(seam, 0x00477b20, s, &[delta]);
            let facing = tagged(seam, s, 5, &[0]) as f32;
            let raw = seam_call(seam, 0x004759f0, s, &[(facing + inputs.angle_const).to_bits() as i64, angle, 0]);
            // canon: fabs through double, then a second (double)*1.0 rounding
            let difference = ((raw as f32).abs() as f64) as f32;
            let difference = ((difference as f64) * 1.0) as f32;
            let counter = tagged(seam, proc, 6, &[]) as f32;
            if difference > counter * inputs.threshold_const {
                seam_call(seam, 0x00703430, d, &[inputs.source_pos[0], 0]);
            }
        }
    }
    if (task.word(0x90) as i32) > 0 {
        let v = (task.word(0x90) as i32).wrapping_sub(inputs.frame_delta as i32);
        task.set_word(0x90, v as u32);
    } else if tagged(seam, proc, 8, &[]) != 0 && seam_call(seam, 0x00bd0390, proc, &[]) == 0 {
        let sm = seam_call(seam, 0x00766020, s, &[]);
        let dm = seam_call(seam, 0x00766020, d, &[]);
        let same = sm == dm;
        if task.byte(0xbf) == 0 && seam_call(seam, 0x005a3cc0, task, &[]) == 0 && tagged(seam, s, 3, &[]) != 0 {
            seam_call(seam, 0x006f8ce0, s, &[]);
        }
        if same {
            if d.word(0) != other.word(0) {
                if d.word(0x60) != 0 && d.byte(0x28) == 0 {
                    d.set_word(0x2ac, 0);
                }
            } else if s.word(0x60) != 0 && s.byte(0x28) == 0 {
                s.set_word(0x2ac, 0);
            }
        }
        proc.set_word(0x2ac, 0);
        tagged(seam, other, 2, &[]);
    } else {
        seam_call(seam, 0x007ec020, task, &[1]);
    }
}

/// Global reads for 0x0072b790 supplied by the caller.
pub struct IdlePlayInputs {
    pub anim_state: bool,
    pub threshold_const: f32, // global multiplied by (radius * radius_const)
    pub radius_const: f32,
    pub timer_value: f32, // global timer source value
    pub frame_delta: f32, // global per-frame delta
    pub package_type: i64, // type of the package object, -1 when none
    pub package_previous: bool,
    pub package_type_after: i64, // package type after the type-28 replacement
}

/// 0x0072b790: idle-play decision (MAPPING 2.15). The timer is carried in
/// `timer` (a caller-owned field model).
pub fn idle_play(
    seam: Seam,
    proc: &mut Obj,
    actor: &mut Obj,
    timer: &mut f32,
    inputs: &IdlePlayInputs,
) {
    if tagged(seam, actor, 52, &[]) == 0 {
        return;
    }
    let mut pkg_type = inputs.package_type;
    let has_package = pkg_type >= 0;
    let anim_token = tagged(seam, actor, 54, &[]);
    if has_package && pkg_type == 28 {
        seam_call(seam, 0x0040bdd0, actor, &[]);
        pkg_type = inputs.package_type_after;
    }
    let anim_present = anim_token != 0;
    if tagged(seam, proc, 55, &[]) != 0
        && anim_present
        && seam_call(seam, 0x0045e240, actor, &[]) == 0
        && seam_call(seam, 0x0045e180, actor, &[]) != 0
    {
        tagged(seam, proc, 56, &[0]);
    }
    let radius = tagged(seam, actor, 57, &[]) as f32;
    let stat = seam_call(seam, 0x004edbf0, actor, &[0, 0, 1]) as f32;
    if inputs.anim_state || stat > inputs.threshold_const * (radius * inputs.radius_const) {
        return;
    }
    if has_package && (inputs.package_previous || pkg_type == 26) {
        return;
    }
    if anim_present
        && seam_call(seam, 0x0045e240, actor, &[]) == 0
        && seam_call(seam, 0x0045e180, actor, &[]) != 0
        && tagged(seam, proc, 58, &[]) == -1
        && seam_call(seam, 0x006f7390, actor, &[]) == 0
        && tagged(seam, actor, 59, &[]) == 0
    {
        let value = *timer;
        if value < 0.0 && inputs.timer_value != 0.0 {
            tagged(seam, proc, 60, &[1, 0, 2, 1, 0, 1]); // Play(actor, 0, 2, true, false, true)
            tagged(seam, proc, 61, &[inputs.timer_value.to_bits() as i64]);
            *timer = inputs.timer_value;
        } else {
            let v = value - inputs.frame_delta;
            tagged(seam, proc, 61, &[v.to_bits() as i64]);
            *timer = v;
        }
    }
}

/// 0x0072b630: apply the pending idle animation (MAPPING 2.14).
/// `idle` is the pending idle token (0 = none); `state` and
/// `package_flag` are caller-owned field models.
pub fn apply_idle(
    seam: Seam,
    proc: &mut Obj,
    actor: &mut Obj,
    idle: &mut i64,
    state: &mut i64,
    package_flag: &mut bool,
) {
    let animation = tagged(seam, actor, 48, &[]);
    if animation != 0 && *idle != 0 {
        if seam_call(seam, 0x0045e240, actor, &[]) != 0 {
            tagged(seam, proc, 49, &[16]);
        } else {
            let idle_arg = *idle;
            let sub = seam_call(seam, 0x00552a10, actor, &[idle_arg]);
            seam_call(seam, 0x004649f0, actor, &[idle_arg, 1, sub, *state]);
            *package_flag = false;
            *idle = 0;
            *state = 2;
            if tagged(seam, proc, 50, &[]) != 0 && tagged(seam, proc, 51, &[]) != 0 {
                seam_call(seam, 0x006fd3d0, actor, &[]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn task_inputs() -> TaskInputs {
        TaskInputs {
            player_token: 999,
            frame_delta: 3,
            angle_const: 0.5,
            threshold_const: 2.0,
            source_pos: [10, 0, 0],
            dest_pos: [20, 0, 0],
            active_type: -1,
        }
    }

    #[test]
    fn task_type_not_1c_sets_task_and_returns() {
        let tags = RefCell::new(Vec::new());
        let mut seam = |callee: u32, _: &mut Obj, args: &[i64]| -> i64 {
            if callee == 0 {
                tags.borrow_mut().push(args[0]);
            }
            0
        };
        let mut proc = Obj::new(None);
        let mut other = Obj::new(None);
        let mut task = Obj::new(None);
        task.set_word(0x20, 0x1b);
        task_update(&mut seam, &mut proc, &mut other, &mut task, None, None, &task_inputs());
        assert_eq!(*tags.borrow(), vec![1]); // SetTask only
    }

    #[test]
    fn task_timer_decrements_when_positive() {
        let mut seam = |callee: u32, _: &mut Obj, _: &[i64]| -> i64 {
            match callee {
                0x00766020 => 5,
                _ => 0,
            }
        };
        let mut proc = Obj::new(None);
        let mut other = Obj::new(None);
        let mut task = Obj::new(None);
        task.set_word(0x20, 0x1c);
        task.set_word(0xa4, 1); // skip creation block
        task.set_word(0x1c, 0x100000); // skip facing blocks (bit 20 set)
        task.set_word(0x90, 10);
        let mut s = Obj::new(None);
        s.set_word(0x60, 1);
        let mut d = Obj::new(None);
        d.set_word(0x60, 1);
        task_update(&mut seam, &mut proc, &mut other, &mut task, Some(&mut s), Some(&mut d), &task_inputs());
        assert_eq!(task.word(0x90), 7);
    }

    #[test]
    fn idle_timer_sign_branches() {
        // timer < 0 and source != 0 -> Play + reset; timer == 0 / positive -> decrement
        for (t0, expect_play) in [(-1.0f32, true), (0.0, false), (2.0, false)] {
            let tags = RefCell::new(Vec::new());
            let mut seam = |callee: u32, _: &mut Obj, args: &[i64]| -> i64 {
                match callee {
                    0 => {
                        tags.borrow_mut().push(args[0]);
                        match args[0] {
                            52 => 1,
                            54 => 1,
                            58 => -1,
                            _ => 0,
                        }
                    }
                    0x0045e240 => 0,
                    0x0045e180 => 1,
                    _ => 0,
                }
            };
            let mut proc = Obj::new(None);
            let mut actor = Obj::new(None);
            let mut timer = t0;
            let inputs = IdlePlayInputs {
                anim_state: false,
                threshold_const: 1.0,
                radius_const: 1.0,
                timer_value: 5.0,
                frame_delta: 0.25,
                package_type: -1,
                package_previous: false,
                package_type_after: -1,
            };
            idle_play(&mut seam, &mut proc, &mut actor, &mut timer, &inputs);
            let played = tags.borrow().contains(&60);
            assert_eq!(played, expect_play, "t0={t0}");
            if expect_play {
                assert_eq!(timer, 5.0);
            } else {
                assert_eq!(timer, t0 - 0.25);
            }
        }
    }

    #[test]
    fn apply_idle_flag_branch() {
        let tags = RefCell::new(Vec::new());
        let mut seam = |callee: u32, _: &mut Obj, args: &[i64]| -> i64 {
            if callee == 0 {
                tags.borrow_mut().push(args[0]);
                return 1;
            }
            match callee {
                0x0045e240 => 1, // -> SetFlags(16)
                _ => 0,
            }
        };
        let mut proc = Obj::new(None);
        let mut actor = Obj::new(None);
        let mut idle = 7i64;
        let mut state = 0i64;
        let mut flag = true;
        apply_idle(&mut seam, &mut proc, &mut actor, &mut idle, &mut state, &mut flag);
        assert!(tags.borrow().contains(&49));
        assert_eq!(idle, 7); // unchanged on the flag branch
    }
}
