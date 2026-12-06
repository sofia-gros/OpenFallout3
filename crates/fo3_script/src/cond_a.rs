//! Condition evaluators group A. Hex VAs in comments are evidence anchors.

// 0x00513e70 IsCombatTarget
pub struct Ref13e70 { pub block_post_anim: bool, pub is_combat_target: bool }
pub fn eval_00513e70(r: Option<&Ref13e70>, debug: bool, log: &mut Vec<String>) -> (bool, f64) {
    let mut v = 0.0f64;
    if let Some(r) = r { if r.block_post_anim && r.is_combat_target { v = 1.0; } }
    if debug { log.push(format!("IsCombatTarget >> {:.2}", v)); }
    (true, v)
}

// 0x00510960 disposition with cache globals as explicit state
#[derive(Default)]
pub struct DispCache { pub a: Option<u64>, pub b: Option<u64>, pub val: f32 }
pub struct Ref10960 { pub id: u64, pub slot64: bool, pub disp: i32, pub name: String }
pub fn eval_00510960(actor: Option<&Ref10960>, target: Option<&Ref10960>, cache: &mut DispCache, debug: bool, log: &mut Vec<String>, seam_calls: &mut u32) -> (bool, f64) {
    let mut out = 0.0f64;
    let p = actor.filter(|a| a.slot64);
    let q = target.filter(|t| t.slot64);
    if let (Some(p), Some(q)) = (p, q) {
        if cache.a == Some(p.id) && cache.b == Some(q.id) { out = cache.val as f64; }
        else { *seam_calls += 1; let value = p.disp; cache.b = Some(q.id); cache.a = Some(p.id); let d = value as f64; out = d; cache.val = d as f32; }
        if debug { log.push(format!("{:.20} disposition to {:.20} is {:.1}", p.name, q.name, out)); }
    }
    (true, out)
}

// 0x00513ae0 aggro radius violated
pub struct Ref13ae0 { pub is_actor: bool, pub proc_target_field20: Option<u32> }
pub fn eval_00513ae0(r: Option<&Ref13ae0>, name: &str, debug: bool, log: &mut Vec<String>) -> (bool, f64) {
    let mut result = 0.0f64;
    let r = match r { None => return (true, result), Some(x) => x };
    if !r.is_actor { return (true, result); }
    if let Some(f) = r.proc_target_field20 { if f == 0xe { result = 1.0; } }
    if debug {
        if result > 0.0 { log.push(format!("{} has his aggro radius violated ", name)); return (true, result); }
        log.push(format!("{} does not have his aggro radius violated ", name));
    }
    (true, result)
}

// 0x00515770
pub struct Ref15770 { pub is_actor: bool, pub info_value: Option<f64> }
pub fn eval_00515770(o: Option<&Ref15770>) -> (bool, f64) {
    let mut result = 0.0f64;
    if let Some(o) = o { if o.is_actor { if let Some(v) = o.info_value { result = v; } } }
    (true, result)
}

// 0x00510f70 codex rank; rank_table is a seam for the global table at 0x00f4eb6c
pub struct Actor10f70 { pub valid: bool, pub owner: Option<Owner10f70> }
pub struct Owner10f70 { pub info: Option<Info10f70> }
pub struct Info10f70 { pub form: Option<(u32, usize)> } // (type, rank)
pub fn eval_00510f70(a: Option<&Actor10f70>, rank_table: &[f64], debug: bool, log: &mut Vec<String>) -> (bool, f64) {
    let mut result = 0.0f64;
    if let Some(a) = a { if a.valid { if let Some(owner) = &a.owner {
        match &owner.info { Some(info) => { if let Some((ty, rank)) = info.form { if ty == 0x28 { result = rank_table[rank]; } else { result = 1.0; } } else { result = 1.0; } } None => { result = 1.0; } }
    } } }
    if debug { log.push(format!("{}", result)); }
    (true, result)
}

// 0x00510b20 armor rating (metric id 18)
pub struct Obj10b20 { pub predicate: bool, pub metric18: f64 }
pub fn eval_00510b20(o: Option<&Obj10b20>, debug: bool, log: &mut Vec<String>) -> (bool, f64) {
    let mut out = 0.0f64;
    if let Some(o) = o { if o.predicate { out = o.metric18; if debug { log.push(format!("Armor Rating: {:0.2}", out)); } } }
    (true, out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t13e70() { let mut l=vec![]; assert_eq!(eval_00513e70(Some(&Ref13e70{block_post_anim:true,is_combat_target:true}),false,&mut l).1,1.0); assert_eq!(eval_00513e70(Some(&Ref13e70{block_post_anim:false,is_combat_target:true}),false,&mut l).1,0.0); assert_eq!(eval_00513e70(None,false,&mut l).1,0.0); }
    #[test] fn t10960() { let mut c=DispCache::default(); let mut l=vec![]; let mut calls=0; let a=Ref10960{id:1,slot64:true,disp:7,name:"a".into()}; let b=Ref10960{id:2,slot64:true,disp:0,name:"b".into()}; assert_eq!(eval_00510960(Some(&a),Some(&b),&mut c,false,&mut l,&mut calls).1,7.0); assert_eq!(calls,1); assert_eq!(eval_00510960(Some(&a),Some(&b),&mut c,false,&mut l,&mut calls).1,7.0); assert_eq!(calls,1); let a2=Ref10960{slot64:false,..Ref10960{id:1,slot64:false,disp:7,name:"a".into()}}; assert_eq!(eval_00510960(Some(&a2),Some(&b),&mut c,false,&mut l,&mut calls).1,0.0); }
    #[test] fn t13ae0() { let mut l=vec![]; assert_eq!(eval_00513ae0(Some(&Ref13ae0{is_actor:true,proc_target_field20:Some(0xe)}),"n",false,&mut l).1,1.0); assert_eq!(eval_00513ae0(Some(&Ref13ae0{is_actor:true,proc_target_field20:Some(13)}),"n",false,&mut l).1,0.0); assert_eq!(eval_00513ae0(Some(&Ref13ae0{is_actor:true,proc_target_field20:None}),"n",false,&mut l).1,0.0); }
    #[test] fn t15770() { assert_eq!(eval_00515770(Some(&Ref15770{is_actor:true,info_value:Some(2.5)})).1,2.5); assert_eq!(eval_00515770(Some(&Ref15770{is_actor:true,info_value:None})).1,0.0); }
    #[test] fn t10f70() { let mut l=vec![]; let t=[0.0,0.0,9.0]; let mk=|info| Actor10f70{valid:true,owner:Some(Owner10f70{info})}; assert_eq!(eval_00510f70(Some(&mk(Some(Info10f70{form:Some((0x28,2))}))),&t,false,&mut l).1,9.0); assert_eq!(eval_00510f70(Some(&mk(Some(Info10f70{form:None}))),&t,false,&mut l).1,1.0); assert_eq!(eval_00510f70(Some(&mk(None)),&t,false,&mut l).1,1.0); assert_eq!(eval_00510f70(Some(&Actor10f70{valid:true,owner:None}),&t,false,&mut l).1,0.0); }
    #[test] fn t10b20() { let mut l=vec![]; assert_eq!(eval_00510b20(Some(&Obj10b20{predicate:true,metric18:12.5}),false,&mut l).1,12.5); assert_eq!(eval_00510b20(Some(&Obj10b20{predicate:false,metric18:12.5}),false,&mut l).1,0.0); }
}
