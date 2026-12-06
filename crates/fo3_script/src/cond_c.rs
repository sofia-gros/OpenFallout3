//! Condition evaluators group C.

// 0x0050ff60 Activate -- early return bypasses *out write and log
pub struct ActorFf60 { pub active: bool, pub has_process: bool, pub checked_ok: bool }
pub struct RefFf60 { pub is_actor: bool, pub global_check: bool, pub call_success: bool }
pub fn eval_0050ff60(r: Option<&RefFf60>, form_checked: Option<&ActorFf60>, out: &mut f64, events: &mut Vec<String>, debug: bool, log: &mut Vec<String>) -> bool {
    let mut value: i32 = 0;
    if let (Some(r), Some(actor)) = (r, form_checked) {
        if r.is_actor {
            let active = actor.active;
            events.push("activate".into());
            if active && actor.has_process && r.global_check { return true; }
            if r.call_success { value = 100; }
            *out = value as f64;
        }
    }
    if debug { log.push(format!("{}", value)); }
    true
}

// 0x00514fc0 VATS target height
#[derive(Clone, Copy, Default)]
pub struct Pt { pub x: f32, pub y: f32, pub z: f32 }
pub struct Target14fc0 { pub valid_m0: bool, pub dst: Option<Dst14fc0> }
pub struct Dst14fc0 { pub fb: i32, pub is_actor: bool, pub limb_pos: Option<Pt>, pub pos3d: Option<Pt>, pub pos: Pt }
pub fn eval_00514fc0(mode: u32, target: Option<&Target14fc0>, player_z: f32, debug: bool, log: &mut Vec<String>) -> (bool, f64) {
    let mut h = 0.0f64;
    if mode == 4 {
        if let Some(t) = target { if t.valid_m0 { if let Some(dst) = &t.dst {
            let mut f = false; let mut kpos = Pt::default();
            if dst.fb != -1 && dst.is_actor { if let Some(lp) = dst.limb_pos { kpos = lp; f = true; } }
            if !f { kpos = dst.pos3d.unwrap_or(dst.pos); }
            h = (kpos.z - player_z) as f64;
        } } }
    }
    if debug { log.push(format!("VATS Target Height >> {:0.2}", h)); }
    (true, h)
}

// 0x0051ff40 toggle
pub struct ProcFf40 { pub field21f: bool, pub field220: bool }
pub fn eval_0051ff40(this_present: bool, global: &mut u32, actor_field: Option<&mut ProcFf40>, debug: bool, log: &mut Vec<String>) -> bool {
    if !this_present { *global ^= 1; if debug { log.push(format!("toggle {}", global)); } return true; }
    if let Some(p) = actor_field { p.field220 = p.field21f && (p.field220 ^ true); if debug { log.push(format!("actor {}", p.field220)); } }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tff60() { let mut out=9.0; let mut e=vec![]; let mut l=vec![]; let r=RefFf60{is_actor:true,global_check:false,call_success:true}; let a=ActorFf60{active:false,has_process:false,checked_ok:true}; eval_0050ff60(Some(&r),Some(&a),&mut out,&mut e,false,&mut l); assert_eq!(out,100.0);
        let mut out2=9.0; let r2=RefFf60{is_actor:true,global_check:true,call_success:true}; let a2=ActorFf60{active:true,has_process:true,checked_ok:true}; eval_0050ff60(Some(&r2),Some(&a2),&mut out2,&mut e,false,&mut l); assert_eq!(out2,9.0);
        let mut out3=9.0; let r3=RefFf60{is_actor:true,global_check:false,call_success:false}; eval_0050ff60(Some(&r3),Some(&a),&mut out3,&mut e,false,&mut l); assert_eq!(out3,0.0); }
    #[test] fn t14fc0() { let mut l=vec![]; assert_eq!(eval_00514fc0(3,None,100.0,false,&mut l).1,0.0); let t=Target14fc0{valid_m0:true,dst:Some(Dst14fc0{fb:1,is_actor:true,limb_pos:Some(Pt{x:0.0,y:0.0,z:130.0}),pos3d:None,pos:Pt::default()})}; assert_eq!(eval_00514fc0(4,Some(&t),100.0,false,&mut l).1,30.0); let t2=Target14fc0{valid_m0:true,dst:Some(Dst14fc0{fb:-1,is_actor:false,limb_pos:None,pos3d:None,pos:Pt{x:0.0,y:0.0,z:110.0}})}; assert_eq!(eval_00514fc0(4,Some(&t2),100.0,false,&mut l).1,10.0); }
    #[test] fn t1ff40() { let mut l=vec![]; let mut g=0u32; eval_0051ff40(false,&mut g,None,false,&mut l); assert_eq!(g,1); let mut p=ProcFf40{field21f:false,field220:true}; eval_0051ff40(true,&mut g,Some(&mut p),false,&mut l); assert_eq!(p.field220,false); let mut p2=ProcFf40{field21f:true,field220:true}; eval_0051ff40(true,&mut g,Some(&mut p2),false,&mut l); assert_eq!(p2.field220,false); let mut p3=ProcFf40{field21f:true,field220:false}; eval_0051ff40(true,&mut g,Some(&mut p3),false,&mut l); assert_eq!(p3.field220,true); }
}
