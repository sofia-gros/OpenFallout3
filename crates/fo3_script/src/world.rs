//! World / cell / grass functions.

// 0x00503ea0 load cell: scripted file seam
pub struct FileEa0 { pub loaded: bool, pub label: u32, pub dc410: bool }
#[derive(Default)]
pub struct CellEa0 { pub loaded_flag: bool, pub events: Vec<String> }
pub fn eval_00503ea0(existing: Option<CellEa0>, files: &[FileEa0], world_data_present: bool, loading: bool, events: &mut Vec<String>) -> (Option<CellEa0>, bool) {
    let mut i = true;
    let mut p = existing;
    events.push("global_set".into());
    let needs = match &p { None => true, Some(c) => !c.loaded_flag };
    if needs {
        for f in files {
            if f.loaded {
                if p.is_none() {
                    let mut c = CellEa0::default();
                    c.events.push("set_false".into()); c.events.push("init".into()); c.events.push("set_xy".into()); c.events.push("register".into());
                    if world_data_present { c.events.push("world_data".into()); }
                    c.events.push("load_file".into());
                    i = true; // load-from-file seam return: modelled true (see MAPPING, FIN check)
                    p = Some(c);
                } else if f.label & 0x4000 == 0 { if let Some(c) = &mut p { c.events.push("load_file".into()); } }
                if !f.dc410 { i = false; }
            }
        }
        if let Some(c) = &mut p { c.events.push("mark_loaded".into()); c.events.push(format!("set_loading_{}", !loading)); c.events.push("finish".into()); c.events.push(format!("restore_loading_{}", loading)); c.events.push("post".into()); c.loaded_flag = true; }
    }
    if !i { events.push("error_report".into()); }
    (p, i)
}

// 0x00503cd0 find world by name
pub struct Grid3cd0 { pub coord1: f32, pub coord2: f32, pub coord3: f32, pub coord4: f32, pub offsets: Vec<i32>, pub base: i32 }
pub struct File3cd0 { pub grid: Option<Grid3cd0>, pub index_map: Vec<i32>, pub cell_type: u32, pub chunk: u32, pub chunk_size: u32, pub name: String }
pub fn eval_00503cd0(files: &[File3cd0], name: &str, seeks: &mut Vec<i32>) -> Option<(i32, i32)> {
    for f in files {
        let grid = match &f.grid { None => continue, Some(g) => g };
        let inner_start = (grid.coord2 as i32) >> 12;
        let outer_limit = (grid.coord3 as i32) >> 12;
        let inner_limit = (grid.coord4 as i32) >> 12;
        let mut pos_x = (grid.coord1 as i32) >> 12;
        while pos_x <= outer_limit {
            let mut pos_y = inner_start;
            while pos_y <= inner_limit {
                // canon index comes from the index seam (file, posX, posY): modelled by index_map in row-major order
                let lin = ((pos_x - ((grid.coord1 as i32) >> 12)) * (inner_limit - inner_start + 1) + (pos_y - inner_start)) as usize;
                let index2 = f.index_map.get(lin).copied().unwrap_or(-1);
                if index2 != -1 {
                    let offset = grid.offsets[index2 as usize];
                    if offset != 0 {
                        seeks.push(offset + grid.base);
                        if f.cell_type == 57 && f.chunk == 0x44494445 {
                            let _size = f.chunk_size + 1;
                            if f.name.eq_ignore_ascii_case(name) { return Some((pos_x, pos_y)); }
                        }
                    }
                }
                pos_y += 1;
            }
            pos_x += 1;
        }
    }
    None
}

// 0x005190a0 cleanup lists
pub struct Item190a0 { pub id: u32, pub has_base: bool, pub has_process: bool, pub flag15: bool, pub value_b8: f32 }
pub fn eval_005190a0(list1: &mut Vec<u32>, list2: &mut Vec<u32>, list3: Vec<Item190a0>, global_present: bool, deletables: Vec<u32>, events: &mut Vec<String>) -> Vec<u32> {
    events.push("enter_cs".into());
    let mut kept = Vec::new();
    while let Some(h) = list1.first().copied() { list1.remove(0); events.push(format!("fn91e0:{}", h)); }
    while let Some(h) = list2.first().copied() { list2.remove(0); events.push(format!("fn9500:{}", h)); }
    for item in list3 {
        let remove = !item.has_base || !item.has_process || (!item.flag15 && global_present && !(item.value_b8 > 0.0));
        if remove { events.push(format!("remove:{}", item.id)); } else { kept.push(item.id); }
    }
    for d in deletables { events.push(format!("delete:{}", d)); }
    events.push("leave_cs".into());
    kept
}

// 0x00504300 grass params
#[derive(Clone, Default)]
pub struct GrassObj { pub priority: u32, pub has_form: bool, pub density: f32, pub weight_center: f32, pub weights: [f32; 9], pub mesh: String, pub form_id: u32 }
#[derive(Default)]
pub struct GrassParam { pub name: Option<String>, pub form_id: u32, pub samples: [f32; 9] }
pub fn eval_00504300(handler_present: bool, min: (f32, f32), max: (f32, f32), objs: &[GrassObj], cell_ok: bool, data_present: bool, results: &mut [GrassParam], wave_offset: f32) {
    if !handler_present || results.is_empty() { return; }
    let count = results.len();
    let center = ((min.0 + max.0) / 2.0, (min.1 + max.1) / 2.0);
    let delta = ((max.0 - min.0) / 2.0, (max.1 - min.1) / 2.0);
    if !cell_ok { return; }
    let mut locations = [(0.0f32, 0.0f32); 9];
    for i in 0..9 { locations[i] = (min.0 + (i % 3) as f32 * delta.0, min.1 + (i / 3) as f32 * delta.1); }
    let _ = center;
    if !data_present { return; }
    let mut gen: Vec<&GrassObj> = Vec::new();
    for pass in 0..2 { for o in objs { let pri = if pass == 0 { o.priority != 0 } else { o.priority == 0 }; if pri && o.has_form && o.density != 0.0 && o.weight_center != 0.0 { gen.push(o); } } }
    if gen.is_empty() { return; }
    let mut grass_array: Vec<Option<&GrassObj>> = vec![None; count];
    for param in 0..count {
        results[param].samples = [0.0; 9]; results[param].name = None;
        let g = match gen.get(param) { None => continue, Some(g) => *g };
        grass_array[param] = Some(g);
        results[param].name = Some(format!("data/meshes/{}", g.mesh));
        results[param].form_id = g.form_id;
        let _ = wave_offset;
    }
    for i in 0..9 { for param in 0..count { if let Some(g) = grass_array[param] { if results[param].form_id != 0 { results[param].samples[i] = g.weights[i]; } } } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tea0() { let mut e=vec![]; let files=vec![FileEa0{loaded:true,label:0,dc410:true}]; let (p,i)=eval_00503ea0(None,&files,false,false,&mut e); assert!(i); let c=p.unwrap(); assert_eq!(c.events[0],"set_false"); assert!(c.loaded_flag);
        let mut e2=vec![]; let existing=CellEa0{loaded_flag:true,events:vec![]}; let (p2,_)=eval_00503ea0(Some(existing),&files,false,false,&mut e2); assert!(p2.unwrap().events.is_empty()); }
    #[test] fn t3cd0() { let mut seeks=vec![]; let f=File3cd0{grid:Some(Grid3cd0{coord1:8192.0,coord2:0.0,coord3:8192.0,coord4:0.0,offsets:vec![50],base:10}),index_map:vec![0],cell_type:57,chunk:0x44494445,chunk_size:4,name:"World".into()}; assert_eq!(eval_00503cd0(&[f],"world",&mut seeks),Some((2,0))); assert_eq!(seeks,vec![60]); }
    #[test] fn t190a0() { let mut e=vec![]; let kept=eval_005190a0(&mut vec![1],&mut vec![2],vec![Item190a0{id:1,has_base:false,has_process:false,flag15:false,value_b8:0.0}, Item190a0{id:2,has_base:true,has_process:true,flag15:true,value_b8:0.0}, Item190a0{id:3,has_base:true,has_process:true,flag15:false,value_b8:1.0}, Item190a0{id:4,has_base:true,has_process:true,flag15:false,value_b8:0.0}],true,vec![9],&mut e); assert_eq!(kept,vec![2,3]); }
    #[test] fn t4300() { let objs=vec![GrassObj{priority:1,has_form:true,density:50.0,weight_center:1.0,weights:[1.0;9],mesh:"grass.nif".into(),form_id:77}]; let mut res=vec![GrassParam::default()]; eval_00504300(true,(0.0,0.0),(4.0,6.0),&objs,true,true,&mut res,0.0); assert_eq!(res[0].name.as_deref(),Some("data/meshes/grass.nif")); assert_eq!(res[0].samples[4],1.0); }
}
