//! Controller / resource / actor-tick / face-apply drafts.

// ---------- 0059c5e0 ----------
// Canon: only when obj && obj.v100() && ctrl && global_ptr &&
// settings(1).enabled. Then: ctrl.set_pos(obj pos); weight: if settings.mode
// { ctrl.set_weight_1(1.0); weight=1 } else { ctrl.reset_weight();
// weight=ctrl.get_weight() }. ctrl.build_state(&state, weight).
// changed=false; if state.ff0 { changed=true; obj.v13c(state.ffc as u8) }
// obj.v130(changed).
// If weight<=0: obj.v128(false); obj.v12c(false).
// Else: changed=false; count=branch_count(self); if count>0: current =
// ctrl.current_index(ctrl.get_weight()); per i: if current==i {changed=true;
// obj.v134(i, state.f38 as u8)} else obj.v134(i,255). obj.v128(changed).
// If !global_check(): obj.v12c(false) else { changed=false; if ctrl:
// count2=ctrl.leaf_count(); if count2>0 { if state.f78||state.fb4: per i:
// f78&&f80==i -> {changed=true; v138(i,f7c)} else f b4&&fbc==i ->
// {changed=true; v138(i,fb8)} else v138(i,255). } if output present: result =
// (ctrl.alt()? alt.get(&value) : ctrl.get(&value)); output.send(result,value).
// obj.v12c(changed). }
pub struct CtrlState {
    pub ff0: bool,
    pub ffc: i32,
    pub f38: i32,
    pub f78: bool,
    pub f80: i32,
    pub f7c: i32,
    pub fb4: bool,
    pub fbc: i32,
    pub fb8: i32,
}
pub struct CtrlIn {
    pub obj_present: bool,
    pub obj_v100: bool,
    pub ctrl_present: bool,
    pub global_ptr: bool,
    pub enabled: bool,
    pub mode: bool,
    pub weight_after_reset: f32,
    pub state: CtrlState,
    pub branch_count: i16,
    pub current_index: i16,
    pub global_check: bool,
    pub leaf_count: i16,
    pub output_present: bool,
    pub alt_present: bool,
    pub get_value: i32,
}
pub fn controller_apply(i: &CtrlIn) -> Vec<String> {
    let mut log = Vec::new();
    if !(i.obj_present && i.obj_v100 && i.ctrl_present && i.global_ptr && i.enabled) {
        return log;
    }
    log.push("set_pos".into());
    let weight = if i.mode { log.push("set_weight_1".into()); 1.0 } else { log.push("reset_weight".into()); i.weight_after_reset };
    log.push("build_state".into());
    let mut changed = false;
    if i.state.ff0 { changed = true; log.push(format!("v13c:{}", i.state.ffc as u8)); }
    log.push(format!("v130:{changed}"));
    if weight <= 0.0 {
        log.push("v128:false".into());
        log.push("v12c:false".into());
        return log;
    }
    let mut changed = false;
    if i.branch_count > 0 {
        for idx in 0..i.branch_count {
            if i.current_index == idx { changed = true; log.push(format!("v134:{idx}:{}", i.state.f38 as u8)); }
            else { log.push(format!("v134:{idx}:255")); }
        }
    }
    log.push(format!("v128:{changed}"));
    if !i.global_check {
        log.push("v12c:false".into());
    } else {
        let mut changed = false;
        if i.ctrl_present && i.leaf_count > 0 {
            if i.state.f78 || i.state.fb4 {
                for idx in 0..i.leaf_count {
                    let idx32 = idx as i32;
                    if i.state.f78 && i.state.f80 == idx32 { changed = true; log.push(format!("v138:{idx}:{}", i.state.f7c as u8)); }
                    else if i.state.fb4 && i.state.fbc == idx32 { changed = true; log.push(format!("v138:{idx}:{}", i.state.fb8 as u8)); }
                    else { log.push(format!("v138:{idx}:255")); }
                }
            }
            if i.output_present {
                log.push(format!("output_send:{}", i.get_value));
            }
        }
        log.push(format!("v12c:{changed}"));
    }
    log
}

// ---------- 0059c9c0 ----------
// Canon: if !input || !input.name || !*name || active -> return true.
// MemScope(31). path = prefix + name. r = new Resource; if r.load(path):
//  info=r.info(); if info.b<=3 r.set_mode(2) else { r.set_mode(1);
//  if info.b>6 log-warn(name) } r.set_flag1(1); r.get_size(&w,&h);
//  r.scale(global_scale*w, global_scale*h); r.set_vec(0,-1,-1);
//  r.set_pair(0,4); r.enabled=1; then six zero-setters in order;
//  r.set_scaled_pair(g1*global2, g2*global2).
//  active=1; resource=r; attach(input);
//  started=r.start(0, arg.p, 1); if !started return started (false);
//  r.after(); handle=r.handle(); width=r.width(); height=r.height();
//  notify(input); r.f1(); r.f2(); r.f3(); return true.
// Else delete r; return false.
pub struct LoadIn {
    pub input_present: bool,
    pub name: Option<String>,
    pub active: bool,
    pub load_ok: bool,
    pub info_b: i32,
    pub w: f32,
    pub h: f32,
    pub scale_global: f32,
    pub pair_a: f32,
    pub pair_b: f32,
    pub pair_global: f32,
    pub start_ok: bool,
}
pub fn load_resource(i: &LoadIn) -> (bool, Vec<String>) {
    let mut log = Vec::new();
    let name = match (&i.name, i.input_present) {
        (Some(n), true) if !n.is_empty() => n.clone(),
        _ => return (true, log),
    };
    if i.active { return (true, log); }
    log.push("memscope31".into());
    log.push(format!("load:PATH:{name}"));
    if !i.load_ok {
        log.push("delete_resource".into());
        return (false, log);
    }
    if i.info_b <= 3 { log.push("set_mode:2".into()); }
    else {
        log.push("set_mode:1".into());
        if i.info_b > 6 { log.push(format!("warn:{name}")); }
    }
    log.push("set_flag1:1".into());
    log.push(format!("scale:{}:{}", i.scale_global * i.w, i.scale_global * i.h));
    log.push("set_vec:0:-1:-1".into());
    log.push("set_pair:0:4".into());
    log.push("enabled:1".into());
    for k in 0..6 { log.push(format!("zero_setter:{k}")); }
    log.push(format!("set_scaled_pair:{}:{}", i.pair_a * i.pair_global, i.pair_b * i.pair_global));
    log.push("active:1".into());
    log.push("attach".into());
    if !i.start_ok { log.push("start:0".into()); return (false, log); }
    log.push("start:1".into());
    log.push("after".into());
    log.push("read_handle_wh".into());
    log.push("notify".into());
    log.push("f1".into()); log.push("f2".into()); log.push("f3".into());
    (true, log)
}

// ---------- 00599c30 ----------
// Canon per entry i<count (count snapshotted): ctx.loaded=false; entry null ->
// continue; actor=entry.resolve(); !actor||!controller -> continue;
// helper=lookup(actor); !helper -> continue; keyword = actor.keyword(global)
// (canon evaluates with a redundant actor null-check); !keyword -> continue;
// !controller.check(1) -> continue; controller.fetch(&data); ctx.count =
// controller.count; if force||reset { load(actor,&data); loaded=true;
// reset=false } completed=false, acted=false; pos = global_pos(); delta =
// pos - (unk8c,90,94); distance = delta.length(); near/far thresholds from
// globals, quartered if global flag. near=false, far=false;
// if distance <= far+10 || disabled || global_check() { near=true;
//   if distance <= near+10 || disabled || global_check() { far=true } }
// if reload && !loaded { load; loaded=true }
// if near && !blocked { step1(ctx); acted=true; if far { step2; step3; step4;
//   completed=true } }
// if self-actor.active(): if !completed { list = actor+0xa8; if list.get(0,&v)
//   && v>0 && unk18.available() { step3(ctx) } }
// else if !acted && distance > near_global - 10 { actor.stop(0,1,1,1,1,0) }
// controller.release(). After loop: reload=false.
pub struct TickEntry {
    pub present: bool,
    pub actor: bool,
    pub controller: bool,
    pub helper: bool,
    pub keyword: bool,
    pub check_ok: bool,
    pub active: bool,
    pub list_value: Option<f32>,
    pub available: bool,
}
pub struct TickIn {
    pub force: bool,
    pub reset: bool,
    pub reload: bool,
    pub blocked: bool,
    pub disabled: bool,
    pub global_check: bool,
    pub quarter: bool,
    pub near_thr: f32,
    pub far_thr: f32,
    pub distance: f32,
    pub entries: Vec<TickEntry>,
}
pub fn actor_anim_tick(i: &TickIn) -> (Vec<String>, bool, bool) {
    let mut log = Vec::new();
    let mut reset = i.reset;
    for e in &i.entries {
        if !e.present { continue; }
        if !e.actor || !e.controller { continue; }
        if !e.helper { continue; }
        if !e.keyword { continue; }
        if !e.check_ok { continue; }
        log.push("fetch".into());
        let mut loaded = false;
        if i.force || reset { log.push("load".into()); loaded = true; reset = false; }
        let (mut near_thr, mut far_thr) = (i.near_thr, i.far_thr);
        if i.quarter { near_thr *= 0.25; far_thr *= 0.25; }
        let mut near = false;
        let mut far = false;
        // Canon: the threshold comparisons are double comparisons
        // (float threshold widened, +/- 10.0 in double).
        if i.distance as f64 <= far_thr as f64 + 10.0 || i.disabled || i.global_check {
            near = true;
            if i.distance as f64 <= near_thr as f64 + 10.0 || i.disabled || i.global_check { far = true; }
        }
        if i.reload && !loaded { log.push("load".into()); loaded = true; }
        let mut completed = false;
        let mut acted = false;
        if near && !i.blocked {
            log.push("step1".into());
            acted = true;
            if far { log.push("step2".into()); log.push("step3".into()); log.push("step4".into()); completed = true; }
        }
        if e.active {
            if !completed {
                if let Some(v) = e.list_value {
                    if v > 0.0 && e.available { log.push("step3".into()); }
                }
            }
        } else if !acted && i.distance as f64 > i.near_thr as f64 - 10.0 {
            log.push("stop".into());
        }
        log.push("release".into());
    }
    (log, reset, false)
}

// ---------- 0058f5c0 ----------
// Canon: npc = actor.get_npc(); obj = actor.get_obj90(); val = obj?obj.val:0
// (val unused afterwards in canon). Build matrices A,B via npc.fill (twice).
// age = eval(A,0,0,global_id); if global_dir_flag { age += (double)0.1f;
// if age>=10.0 (double) flag=false } else { age -= (double)0.1f;
// if age<=-10.0 (double) flag=true }.
// apply(B,0,0,global_id,age); combine(A,B,C,0).
// node = actor.node3d(0); loop pass 0..2: count=node.count(); per child:
// geom = child?child.geom:0; skip null; extra = geom extra data; applier =
// extra?extra.applier:0; skip null; applier.apply(C, geom, 0).
// node = actor.node1st(0) at end of each pass.
// race morphs: race = npc.race; morphs = !npc.is_female_check() ?
// race.female : race.male; combine(morphs, B, npc.out_morphs(), 0).
pub struct FaceApplyIn {
    pub dir_flag: bool,
    pub age_base: f32,
    pub children: [Vec<Option<bool>>; 2], // per pass, per child: None no geom, Some(false) no applier, Some(true) apply
    pub female_check: bool,
}
pub fn face_morph_apply(i: &FaceApplyIn) -> (Vec<String>, bool, f32) {
    let mut log = vec!["fill_a".to_string(), "fill_b".to_string(), "eval_age".to_string()];
    let mut flag = i.dir_flag;
    let mut age = i.age_base;
    // Canon: age += (double)0.1f / age -= (double)0.1f — 加減算は
    // double で行い代入時に float 化し、反転判定も double 比較
    // (age >= 10.0 / age <= -10.0) で行う。
    if flag {
        age = ((age as f64) + (0.1f32 as f64)) as f32;
        if (age as f64) >= 10.0 { flag = false; }
    } else {
        age = ((age as f64) - (0.1f32 as f64)) as f32;
        if (age as f64) <= -10.0 { flag = true; }
    }
    log.push(format!("apply_age:{age}"));
    log.push("combine_abc".into());
    for pass in 0..2 {
        for child in &i.children[pass] {
            match child {
                None => {}
                Some(false) => {}
                Some(true) => log.push("apply_child".into()),
            }
        }
        log.push(if pass == 0 { "node1st".into() } else { "node1st".into() });
    }
    log.push(if !i.female_check { "combine_female".into() } else { "combine_male".into() });
    (log, flag, age)
}
