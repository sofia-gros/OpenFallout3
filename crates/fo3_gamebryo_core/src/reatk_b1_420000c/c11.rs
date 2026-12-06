//! Placement: crates/fo3_gamebryo_core/src/reatk_b1_420000c/c11.rs

#[cfg(test)]
#[path = "c11_tests.rs"]
mod tests;

pub struct ObjState {
    pub active: bool,
    /// Holder id from the virtual getter, None = no holder.
    pub holder: Option<u32>,
    pub inner: Option<u32>,
    pub ready: bool,
}

/// 0x00433340: when the object is active, has a holder and is ready,
/// call the holder's inner slot 0x58 with the holder (when the inner
/// exists), then apply with 0 and notify with 0.
pub fn notify_inner(o: &ObjState, event: &mut dyn FnMut(&str)) {
    if !o.active { return; }
    let holder = match o.holder { Some(h) => h, None => return };
    if !o.ready { return; }
    if let Some(inner) = o.inner {
        event(&format!("inner_call:{inner}:{holder}"));
    }
    event("apply:0");
    event("notify:0");
}

pub struct GeomProp {
    /// Property id; 0 models a null property.
    pub id: u32,
    pub flags: u16,
    pub controller: bool,
    /// Result of the clone seam, when cloning happens.
    pub clone_result: Option<u32>,
}

pub struct SceneObj {
    pub geometry: Option<GeomProp>,
    pub node_children: Option<Vec<SceneObj>>,
}

/// 0x00435d30: recursive scene fix-up. For a geometry with a non-null
/// property: when the property's flags do not intersect 0x7000 and it
/// has a controller, clone it and use the clone; then set the property
/// on the geometry. For a node, recurse into children in reverse order.
pub fn fix_props(o: &SceneObj, event: &mut dyn FnMut(&str)) {
    if let Some(g) = &o.geometry {
        if g.id != 0 {
            let mut p = g.id;
            if g.flags & 0x7000 == 0 && g.controller {
                event(&format!("clone:{}", g.id));
                p = g.clone_result.unwrap_or(0);
            }
            event(&format!("set_prop:{p}"));
        }
        return;
    }
    if let Some(children) = &o.node_children {
        for child in children.iter().rev() {
            fix_props(child, event);
        }
    }
}

pub struct Elem {
    pub id: u32,
    pub name: Option<String>,
    pub editor: String,
    pub b: [f32; 4],
}

/// 0x004377c0: cell test sweep. Set flag51, set the global flag, print
/// the banner, take the tick once; for each world element: load it,
/// compute bounds by casting to int and shifting right 12, pick its
/// name (falling back to the editor name when empty), print the start
/// line, and process every stepped cell (existing or created). Then
/// clear the manager list and process each of its entries with the same
/// param/tick; clear flag52.
#[allow(clippy::too_many_arguments)]
pub fn cell_test(param: i32, step: i32, elems: &[Elem],
                 clock: &mut dyn FnMut() -> u32,
                 cell_at: &mut dyn FnMut(i32, i32) -> Option<u32>,
                 cell_create: &mut dyn FnMut(i32, i32) -> Option<u32>,
                 mgr_count: &mut dyn FnMut() -> u32,
                 mgr_get: &mut dyn FnMut(u32) -> u32,
                 event: &mut dyn FnMut(&str)) {
    event("flag51:1");
    event("set_flag:1");
    event("print:Running Cell Test");
    let tick = clock();
    for e in elems {
        event(&format!("load_world:{}", e.id));
        let min_x = (e.b[0] as i32) >> 12;
        let min_y = (e.b[1] as i32) >> 12;
        let max_x = (e.b[2] as i32) >> 12;
        let max_y = (e.b[3] as i32) >> 12;
        let name = match &e.name {
            Some(n) if !n.is_empty() => n.clone(),
            _ => e.editor.clone(),
        };
        event(&format!("start:{}:{}:{}:{}:{}:{}", e.id, name, min_x, min_y, max_x, max_y));
        let mut x = min_x;
        while x < max_x {
            let mut y = min_y;
            while y < max_y {
                let mut p = cell_at(x, y);
                if p.is_none() { p = cell_create(x, y); }
                if let Some(p) = p {
                    event(&format!("process:{p}:{param}:{tick}"));
                }
                y += step;
            }
            x += step;
        }
    }
    event("mgr_clear");
    let count = mgr_count();
    for i in 0..count {
        let q = mgr_get(i);
        event(&format!("process:{q}:{param}:{tick}"));
    }
    event("flag52:0");
}
