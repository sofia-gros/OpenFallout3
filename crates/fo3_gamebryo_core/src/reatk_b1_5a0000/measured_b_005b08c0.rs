// ---- 0x005b08c0: temporary decal effect update -----------------------------
// Trace: finished -> false immediately. Base update result kept. The 3D
// object's property (type 3) alpha is set to age/lifetime unconditionally.
// Past lifetime: detach geometry from the decal node; if that node has a
// parent, register this effect with the parent; then if a parent was found
// and the decal node is childless, detach the decal node from its parent
// and decrement the global counter (seam). Mark finished; return result.
pub trait DecalSeams {
    fn base_update(&mut self, time: f32) -> bool;
    fn property_alpha_write(&mut self, alpha: f32);
    fn decal_node(&mut self) -> usize;
    fn detach_geometry(&mut self, node: usize);
    fn node_parent(&mut self, node: usize) -> usize;
    fn register_with_parent(&mut self, parent: usize);
    fn node_child_count(&mut self, node: usize) -> u32;
    fn detach_node_from_parent(&mut self, node: usize);
    fn decrement_global_counter(&mut self);
}

pub struct DecalEffect {
    pub finished: bool,
    pub age: f32,
    pub lifetime: f32,
}

// 0x005b08c0
pub fn decal_update<S: DecalSeams>(fx: &mut DecalEffect, time: f32, seams: &mut S) -> bool {
    if fx.finished {
        return false;
    }
    let result = seams.base_update(time);
    seams.property_alpha_write(fx.age / fx.lifetime);
    if fx.age > fx.lifetime {
        let mut parent = 0usize;
        let node = seams.decal_node();
        if node != 0 {
            seams.detach_geometry(node);
            let p = seams.node_parent(node);
            if p != 0 {
                parent = p;
                seams.register_with_parent(p);
            }
        }
        if parent != 0 {
            let node2 = seams.decal_node();
            if seams.node_child_count(node2) == 0 {
                let node3 = seams.decal_node();
                seams.detach_node_from_parent(node3);
                seams.decrement_global_counter();
            }
        }
        fx.finished = true;
    }
    result
}
