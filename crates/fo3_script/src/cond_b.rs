//! Condition evaluators group B.

// 0x00515720
pub struct Obj15720 { pub check: bool, pub value: Option<f64> }
pub fn eval_00515720(o: Option<&Obj15720>) -> (bool, f64) { let mut r=0.0; if let Some(o)=o { if o.check { if let Some(v)=o.value { r=v; } } } (true,r) }

// 0x0050fea0 GetAttacked -- canon does NOT zero result first
pub struct RefFea0 { pub v64: bool, pub v280: i32 }
pub fn eval_0050fea0(r: Option<&RefFea0>, result: &mut f64, debug: bool, log: &mut Vec<String>) -> bool {
    if let Some(r)=r { if r.v64 { *result = r.v280 as f64; } }
    if debug { log.push(format!("GetAttacked >> {:0.2}", result)); }
    true
}

// 0x00512160 HasMagicEffect
pub struct Ref12160 { pub is_actor: bool, pub magic_target_has: bool }
pub fn eval_00512160(r: Option<&Ref12160>, effect_present: bool, debug: bool, log: &mut Vec<String>) -> (bool,f64) {
    let mut v=0.0; let actor = r.filter(|x| x.is_actor);
    if let Some(a)=actor { if effect_present && a.magic_target_has { v=1.0; } }
    if debug { log.push(format!("Has Magic Effect >> {:0.2}", v)); } (true,v)
}

// 0x00513450
pub struct Actor13450 { pub eligible: bool, pub status: u32 }
pub fn eval_00513450(a: Option<&Actor13450>, debug: bool, log: &mut Vec<String>) -> (bool,f64) {
    let mut r=0.0; if let Some(a)=a { if a.eligible { let s=a.status; if debug { log.push(format!("{}", s)); } if s!=0 { r=1.0; } } } (true,r)
}

// 0x005121e0 IsSpellTarget
pub struct Ref121e0 { pub can_be_spell_target: bool, pub target_check: bool }
pub fn eval_005121e0(r: Option<&Ref121e0>, actor_present: bool, debug: bool, log: &mut Vec<String>) -> (bool,f64) {
    let mut result=0.0; let item = r.filter(|x| x.can_be_spell_target);
    if let Some(it)=item { if actor_present && it.target_check { result=1.0; } }
    if debug { log.push(format!("Is Spell Target >> {:0.2}", result)); } (true,result)
}

// 0x00513230
pub struct Actor13230 { pub valid: bool, pub process_query: Option<f64> }
pub fn eval_00513230(a: Option<&Actor13230>) -> (bool,f64) { let mut r=0.0; if let Some(a)=a { if a.valid { if let Some(q)=a.process_query { r=q; } } } (true,r) }

// 0x00512360 player value (identity comparison against player seam id)
pub fn eval_00512360(obj_id: Option<u64>, player_id: u64, player_value: f64, debug: bool, log: &mut Vec<String>) -> (bool,f64) {
    let mut r=0.0; if obj_id==Some(player_id) { r=player_value; } if debug { log.push(format!("{}", r)); } (true,r)
}

// 0x0050fa70 GetFurnitureMarkerID -- canon casts int to float, then widens
pub struct RefFa70 { pub is_actor: bool, pub process_marker: Option<i32> }
pub fn eval_0050fa70(o: Option<&RefFa70>, debug: bool, log: &mut Vec<String>) -> (bool,f64) {
    let mut r=0.0; if let Some(o)=o { if o.is_actor { if let Some(id)=o.process_marker { r = (id as f32) as f64; } } }
    if debug { log.push(format!("GetFurnitureMarkerID >> {:0.2}", r)); } (true,r)
}

// 0x005119f0
pub struct Obj119f0 { pub valid: bool, pub enabled: bool }
pub fn eval_005119f0(o: Option<&Obj119f0>, debug: bool, log: &mut Vec<String>) -> (bool,f64) { let mut r=0.0; if let Some(o)=o { if o.valid && o.enabled { r=1.0; } } if debug { log.push(format!("{}", r)); } (true,r) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn t15720(){ assert_eq!(eval_00515720(Some(&Obj15720{check:true,value:Some(3.25)})).1,3.25); assert_eq!(eval_00515720(Some(&Obj15720{check:true,value:None})).1,0.0); }
    #[test] fn tfea0(){ let mut l=vec![]; let mut r=4.0; eval_0050fea0(None,&mut r,false,&mut l); assert_eq!(r,4.0); eval_0050fea0(Some(&RefFea0{v64:true,v280:3}),&mut r,false,&mut l); assert_eq!(r,3.0); }
    #[test] fn t12160(){ let mut l=vec![]; assert_eq!(eval_00512160(Some(&Ref12160{is_actor:true,magic_target_has:true}),true,false,&mut l).1,1.0); assert_eq!(eval_00512160(Some(&Ref12160{is_actor:true,magic_target_has:true}),false,false,&mut l).1,0.0); }
    #[test] fn t13450(){ let mut l=vec![]; assert_eq!(eval_00513450(Some(&Actor13450{eligible:true,status:0}),false,&mut l).1,0.0); assert_eq!(eval_00513450(Some(&Actor13450{eligible:true,status:5}),false,&mut l).1,1.0); }
    #[test] fn t121e0(){ let mut l=vec![]; assert_eq!(eval_005121e0(Some(&Ref121e0{can_be_spell_target:true,target_check:true}),true,false,&mut l).1,1.0); assert_eq!(eval_005121e0(Some(&Ref121e0{can_be_spell_target:true,target_check:true}),false,false,&mut l).1,0.0); }
    #[test] fn t13230(){ assert_eq!(eval_00513230(Some(&Actor13230{valid:true,process_query:Some(7.5)})).1,7.5); assert_eq!(eval_00513230(Some(&Actor13230{valid:true,process_query:None})).1,0.0); }
    #[test] fn t12360(){ let mut l=vec![]; assert_eq!(eval_00512360(Some(9),9,42.0,false,&mut l).1,42.0); assert_eq!(eval_00512360(Some(8),9,42.0,false,&mut l).1,0.0); }
    #[test] fn tfa70(){ let mut l=vec![]; assert_eq!(eval_0050fa70(Some(&RefFa70{is_actor:true,process_marker:Some(3)}),false,&mut l).1,3.0); }
    #[test] fn t119f0(){ let mut l=vec![]; assert_eq!(eval_005119f0(Some(&Obj119f0{valid:true,enabled:true}),false,&mut l).1,1.0); assert_eq!(eval_005119f0(Some(&Obj119f0{valid:true,enabled:false}),false,&mut l).1,0.0); }
}
