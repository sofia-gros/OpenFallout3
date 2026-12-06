//! Miscellaneous functions.

// 0x0051dfe0 select field offset
pub fn eval_0051dfe0(first: u32) -> u32 { if first != 0 { 0x3f8 } else { 0x458 } }

// 0x0051fc70 console vector command
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quad { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
fn clamp_f(v: f32, lo: f32, hi: f32) -> f32 { let t = if v < hi { v } else { hi }; if t > lo { t } else { lo } }
fn clamp_angle(x: &mut f32) { if *x != -1.0 { *x = clamp_f(*x, 0.0, 90.0); *x = ((*x as f64) * 0.01745329238474369).cos() as f32; } }
fn clamp_unit(x: &mut f32) { if *x != -1.0 { *x = clamp_f(*x, 0.0, 1.0); } }
pub fn eval_0051fc70(obj_present: bool, global_vec: Quad, parse_result: Option<Quad>, target_present: bool, debug_flag: bool, applied: &mut Option<Quad>, console: &mut Vec<String>) -> bool {
    if obj_present {
        let mut v = global_vec; v.x *= -1.0; v.y *= -1.0; v.z *= -1.0; v.w *= -1.0;
        let mut v2 = match parse_result { None => return false, Some(p) => { let _ = &mut v; p } };
        // canon parse writes through pointers into v; modelled as parse returning the written v
        clamp_angle(&mut v2.x); clamp_angle(&mut v2.y); clamp_unit(&mut v2.z); clamp_unit(&mut v2.w);
        if target_present { *applied = Some(v2); return true; }
    } else if debug_flag { console.push("No Reference Selected".into()); }
    true
}

// 0x0051f980 set refraction (command)
pub struct RefF980 { pub is_actor: bool, pub node_present: bool }
pub fn eval_0051f980(guard_a: bool, guard_b: u32, parse: Option<f32>, refr: &RefF980, player_is_actor: bool, events: &mut Vec<String>, debug: bool, log: &mut Vec<String>, name: &str) -> bool {
    if guard_a && guard_b >= 2 {
        let mut enabled = match parse { None => return false, Some(v) => v };
        let _ = player_is_actor;
        enabled = if enabled < 1.0 { enabled } else { 1.0 }; enabled = if enabled > 0.0 { enabled } else { 0.0 };
        // canon order: Max(Min(enabled,1),0) with Min(a,b)=a<b?a:b, Max(a,b)=a>b?a:b -- same result as above two steps
        let alpha = enabled > 0.0;
        if refr.is_actor { events.push(format!("actor_refraction:{}:{}", alpha, enabled)); }
        else if refr.node_present { events.push("node:false:0:false".into()); events.push("node:false:0:true".into()); events.push(format!("node:{}:{}", alpha, enabled)); }
        if debug { log.push(format!("{} refraction has been set to {}", name, enabled)); }
    }
    true
}

// 0x0051f140 build placer node
pub struct CellF140 { pub interior: bool, pub placer: bool, pub angle: f32, pub gx: i32, pub gy: i32 }
pub fn eval_0051f140(cur: &CellF140, grid: &[Vec<Option<CellF140>>], count: usize, z: f32, placements: &mut Vec<(f32, f32, f32)>, rotate: &mut Option<f32>, events: &mut Vec<String>) -> bool {
    if cur.interior {
        if cur.placer { placements.push((0.0, 0.0, z)); let angle = cur.angle * -1.0; if angle != 0.0 { *rotate = Some(angle); } }
    } else {
        for i in 0..count { for j in 0..count { if let Some(cell) = &grid[i][j] { if cell.placer { placements.push(((cell.gx << 12) as f32, (cell.gy << 12) as f32, z)); } } } }
    }
    events.push("update".into()); events.push("finalize".into()); events.push("add_node".into());
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tdfe0() { assert_eq!(eval_0051dfe0(1), 0x3f8); assert_eq!(eval_0051dfe0(0), 0x458); }
    #[test] fn tfc70() { let mut app=None; let mut con=vec![]; let g=Quad{x:0.0,y:0.0,z:0.0,w:0.0}; assert!(eval_0051fc70(true,g,Some(Quad{x:0.0,y:200.0,z:2.0,w:-1.0}),true,false,&mut app,&mut con)); let a=app.unwrap(); assert_eq!(a.x,1.0); assert!(a.y.abs() < 1e-6); assert_eq!(a.z,1.0); assert_eq!(a.w,-1.0);
        let mut app2=None; assert!(!eval_0051fc70(true,g,None,true,false,&mut app2,&mut con)); }
    #[test] fn tf980() { let mut e=vec![]; let mut l=vec![]; let r=RefF980{is_actor:true,node_present:false}; assert!(eval_0051f980(true,2,Some(1.7),&r,false,&mut e,false,&mut l,"n")); assert_eq!(e[0],"actor_refraction:true:1"); let mut e2=vec![]; assert!(eval_0051f980(true,1,Some(0.5),&r,false,&mut e2,false,&mut l,"n")); assert!(e2.is_empty()); assert!(!eval_0051f980(true,2,None,&r,false,&mut e2,false,&mut l,"n")); }
    #[test] fn tf140() { let mut pl=vec![]; let mut rot=None; let mut e=vec![]; let cur=CellF140{interior:true,placer:true,angle:0.5,gx:0,gy:0}; assert!(eval_0051f140(&cur,&[],0,10.0,&mut pl,&mut rot,&mut e)); assert_eq!(pl,vec![(0.0,0.0,10.0)]); assert_eq!(rot,Some(-0.5));
        let mut pl2=vec![]; let mut rot2=None; let cur2=CellF140{interior:false,placer:false,angle:0.0,gx:0,gy:0}; let grid=vec![vec![Some(CellF140{interior:false,placer:true,angle:0.0,gx:2,gy:1})]]; eval_0051f140(&cur2,&grid,1,5.0,&mut pl2,&mut rot2,&mut e); assert_eq!(pl2,vec![(8192.0,4096.0,5.0)]); }
}
