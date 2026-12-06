// 0x0078de60 sound sweep; 0x00787580 player set-parent-cell.
use crate::Id;
pub trait SoundHost {
    fn map_entries(&self) -> Vec<Id>; // refs in map iteration order
    fn map_flag(&self) -> bool;
    fn set_map_flag(&mut self, v: bool);
    fn audible_dist(&self, r: Id) -> f32;
    fn source_strength(&self, r: Id) -> f32;
    fn dist_value(&self, a: Id, r: Id) -> f32;
    fn falloff(&self, strength: f32, audible: f32, value: f32) -> f32; // seam fn at the falloff entry
    fn actor_scale(&self, a: Id) -> f32;
    fn actors(&self) -> Vec<Id>;
    fn is_actor(&self, a: Id) -> bool;
    fn proc_of(&self, a: Id) -> Id;
    fn proc_field42c(&self, p: Id) -> f32;
    fn proc_field430(&self, p: Id) -> f32;
    fn set_proc_field430(&mut self, p: Id, v: f32);
    fn has_queued(&self, p: Id, r: Id) -> bool;
    fn queue_sound(&mut self, p: Id, a: Id, r: Id, value: f32);
    fn can_flag(&self, a: Id) -> bool;
    fn loud_flag(&self, a: Id) -> bool; // second predicate in queued branch
    fn set_actor_flag200(&mut self, a: Id);
    fn move_toward(&mut self, a: Id, r: Id);
    fn set_reported(&mut self, p: Id, v: f32);
    fn player(&self) -> Id;
    fn thresholds(&self) -> (f32, f32); // seam (T1, T2)
}
pub struct SoundReport { pub audible: bool }
pub fn sound_sweep<H: SoundHost>(h: &mut H) -> SoundReport {
    let mut max_value = 0.0f32;
    let mut cleared = false;
    let entries = h.map_entries();
    if !entries.is_empty() {
        h.set_map_flag(true);
    } else if h.map_flag() {
        h.set_map_flag(false);
        cleared = true;
    }
    let (t1, t2) = h.thresholds();
    for r in &entries {
        let r = *r;
        let audible = h.audible_dist(r);
        let strength = h.source_strength(r);
        for a in h.actors() {
            if a == 0 || !h.is_actor(a) { continue; }
            let p = h.proc_of(a);
            if h.proc_field42c(p) > t1 {
                let mut value = h.dist_value(a, r);
                value = h.falloff(strength, audible, value);
                value *= h.actor_scale(a);
                if value > t2 && value > h.proc_field430(p) {
                    if h.can_flag(a) {
                        if !h.has_queued(p, r) { h.queue_sound(p, a, r, value); }
                        else if !h.loud_flag(a) { h.set_actor_flag200(a); }
                        else { h.move_toward(a, r); }
                    }
                    h.set_proc_field430(p, value);
                }
                let cur = h.proc_field430(p);
                h.set_reported(p, cur);
            }
        }
        let player = h.player();
        let pp = h.proc_of(player);
        let mut value = h.dist_value(player, r);
        value = h.falloff(strength, audible, value);
        if value > 0.0 { value *= h.actor_scale(player); }
        if player != 0 && value > 0.0 && value > h.proc_field430(pp) { h.set_proc_field430(pp, value); }
        if value > max_value { max_value = value; }
        let cur = h.proc_field430(pp);
        h.set_reported(pp, cur);
    }
    let report = SoundReport { audible: max_value > 0.0 };
    if cleared {
        for a in h.actors() {
            if a != 0 && h.is_actor(a) {
                let p = h.proc_of(a);
                if p != 0 { h.set_reported(p, 0.0); }
            }
        }
        let pp = h.proc_of(h.player());
        if pp != 0 { h.set_reported(pp, 0.0); }
    }
    report
}

#[derive(Clone, Copy, PartialEq)]
pub struct P2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, PartialEq)]
pub struct P3 { pub x: f32, pub y: f32, pub z: f32 }
pub trait CellHost {
    fn parent_cell(&self) -> Id;
    fn water_locked(&self) -> bool;
    fn cell_has_water(&self, c: Id) -> bool;
    fn cell_water_height(&self, c: Id) -> f32;
    fn water_default(&self) -> f32; // seam
    fn set_water_height(&mut self, v: f32);
    fn call(&mut self, name: &str, arg: i32);
    fn set_parent(&mut self, c: Id);
    fn is_interior(&self, c: Id) -> bool;
    fn set_current_region(&mut self, r: Id);
    fn clear_flag(&mut self);
    fn cell_un700(&self, c: Id) -> i32;
    fn set_un700(&mut self, v: i32);
    fn cell_has_lighting(&self, c: Id) -> bool;
    fn sky_update(&mut self);
    fn phantom_exists(&self) -> bool;
    fn create_phantom(&mut self);
    fn region_list(&self, c: Id) -> Vec<Region>;
    fn current_region(&self) -> Id;
    fn region_data(&self, r: Id, ty: u8) -> Option<DataInfo>;
    fn busy(&self) -> bool;
    fn world_of(&self, c: Id) -> Id;
    fn world_fn(&self, w: Id) -> bool;
    fn global_present(&self) -> bool;
    fn last_form(&self) -> Option<(u8, Id)>; // (form type, id)
    fn player_pos(&self) -> P3;
    fn last_pos(&self) -> P3;
    fn grid_extent(&self) -> f32; // seam
    fn cell_grid(&self, c: Id) -> (i32, i32);
    fn final_calls(&mut self, region: Id, name: Option<String>);
}
#[derive(Clone)]
pub struct Region {
    pub id: Id, pub deleted: bool, pub world: Id, pub areas_empty: bool,
    pub flag40: bool, pub contains_pos: bool, pub corners: [bool; 4],
}
#[derive(Clone)]
pub struct DataInfo { pub id: Id, pub is_override: bool, pub priority: u8, pub targets: Vec<Id>, pub name: String }
pub struct CellState {
    pub targets: Vec<Id>, pub in_full_region: bool, pub moved_far: bool,
    pub regions: Vec<Id>, pub current_region: Id,
}
pub fn set_parent_cell<H: CellHost>(h: &mut H, st: &mut CellState, cell: Id) {
    if cell == h.parent_cell() { return; }
    if !h.water_locked() {
        let v = if cell != 0 && h.cell_has_water(cell) { h.cell_water_height(cell) } else { h.water_default() };
        h.set_water_height(v);
    }
    h.call("extra_clear", 0);
    h.set_parent(cell);
    if cell != 0 {
        if !h.is_interior(cell) { h.set_current_region(0); st.current_region = 0; }
        h.clear_flag();
        let u = h.cell_un700(cell);
        h.set_un700(u);
        if h.cell_has_lighting(cell) { h.sky_update(); }
        h.call("update1fc", 0);
        h.call("lighting_sync", 0);
        if !h.phantom_exists() { h.create_phantom(); }
        h.call("phantom_lighting", 0);
        h.call("cell_misc", 0);
        let world = h.world_of(cell);
        let mut found = false;
        st.in_full_region = false;
        st.regions.clear(); // canon deletes the array object; modelled as clear
        let (ix, iy) = h.cell_grid(cell);
        let x0 = (ix << 12) as f32;
        let x1 = x0 + h.grid_extent();
        let y0 = (iy << 12) as f32;
        let y1 = y0 + h.grid_extent();
        let _corners = [P2 { x: x0, y: y0 }, P2 { x: x0, y: y1 }, P2 { x: x1, y: y0 }, P2 { x: x1, y: y1 }];
        st.targets.clear();
        let mut best: Option<DataInfo> = None;
        for r in h.region_list(cell) {
            if r.deleted || (r.world != 0 && r.world != world) || r.areas_empty { continue; }
            if r.contains_pos {
                if let Some(e) = h.region_data(r.id, 7) {
                    if e.is_override && (best.is_none() || (best.as_ref().unwrap().id != e.id && best.as_ref().unwrap().priority < e.priority)) {
                        st.targets.clear();
                        best = Some(e.clone());
                    }
                    if best.is_none() || best.as_ref().unwrap().id == e.id {
                        for t in &e.targets { st.targets.push(*t); }
                    }
                }
                if r.flag40 {
                    found = true;
                    if r.corners.iter().all(|c| *c) { st.in_full_region = true; }
                }
                // current-region (type 3) selection
                let cur = st.current_region;
                if cur == 0 {
                    h.set_current_region(r.id); st.current_region = r.id;
                } else if let Some(b) = h.region_data(r.id, 3) {
                    let a = h.region_data(cur, 3);
                    let replace = match &a {
                        None => true,
                        Some(av) => (b.is_override && !av.is_override) || (b.is_override == av.is_override && b.priority > av.priority),
                    };
                    if replace { h.set_current_region(r.id); st.current_region = r.id; }
                }
            }
            if r.flag40 { st.regions.push(r.id); }
        }
        if h.global_present() && world != 0 && h.world_fn(world) && !h.busy() && !found {
            match h.last_form() {
                Some((0x39, f)) => { if f != cell { st.moved_far = true; } }
                Some((0x41, f)) => { if f != world { st.moved_far = true; } }
                _ => {
                    let p = h.player_pos();
                    let l = h.last_pos();
                    let (dx, dy, dz) = (p.x - l.x, p.y - l.y, p.z - l.z);
                    if (dx * dx + dy * dy + dz * dz).sqrt() > 2048.0 { st.moved_far = true; }
                }
            }
        }
        let e4 = if st.current_region != 0 { h.region_data(st.current_region, 4) } else { None };
        h.final_calls(st.current_region, e4.map(|d| d.name));
    } else {
        st.targets.clear();
        h.call("no_cell_cleanup", 0);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct SH { flag: bool, reported: Vec<(Id, f32)>, entries: Vec<Id>, f430: f32, f42c: f32 }
    impl SoundHost for SH {
        fn map_entries(&self) -> Vec<Id> { self.entries.clone() }
        fn map_flag(&self) -> bool { self.flag }
        fn set_map_flag(&mut self, v: bool) { self.flag = v; }
        fn audible_dist(&self, _r: Id) -> f32 { 100.0 }
        fn source_strength(&self, _r: Id) -> f32 { 1.0 }
        fn dist_value(&self, _a: Id, _r: Id) -> f32 { 0.5 }
        fn falloff(&self, _s: f32, _a: f32, v: f32) -> f32 { v }
        fn actor_scale(&self, _a: Id) -> f32 { 1.0 }
        fn actors(&self) -> Vec<Id> { vec![7] }
        fn is_actor(&self, _a: Id) -> bool { true }
        fn proc_of(&self, a: Id) -> Id { a + 100 }
        fn proc_field42c(&self, _p: Id) -> f32 { self.f42c }
        fn proc_field430(&self, _p: Id) -> f32 { self.f430 }
        fn set_proc_field430(&mut self, _p: Id, v: f32) { self.f430 = v; }
        fn has_queued(&self, _p: Id, _r: Id) -> bool { true }
        fn queue_sound(&mut self, _p: Id, _a: Id, _r: Id, _v: f32) {}
        fn can_flag(&self, _a: Id) -> bool { true }
        fn loud_flag(&self, _a: Id) -> bool { true }
        fn set_actor_flag200(&mut self, _a: Id) {}
        fn move_toward(&mut self, _a: Id, _r: Id) {}
        fn set_reported(&mut self, p: Id, v: f32) { self.reported.push((p, v)); }
        fn player(&self) -> Id { 1 }
        fn thresholds(&self) -> (f32, f32) { (1.0, 0.1) }
    }
    #[test]
    fn below_threshold_no_report_for_actor() {
        let mut h = SH { entries: vec![3], f42c: 0.5, ..Default::default() };
        let r = sound_sweep(&mut h);
        // only player report (proc 101) present; actor proc 107 absent
        assert!(h.reported.iter().all(|(p, _)| *p != 107));
        assert!(r.audible);
    }
    #[test]
    fn cleared_tail_zeroes() {
        let mut h = SH { entries: vec![], flag: true, ..Default::default() };
        let _ = sound_sweep(&mut h);
        assert!(h.reported.iter().any(|(_, v)| *v == 0.0));
        assert!(!h.flag);
    }
}
