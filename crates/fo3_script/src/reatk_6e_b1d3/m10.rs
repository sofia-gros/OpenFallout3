//! 0x006eb5e0 (main view render: visible-object partition between two culling passes, then finish).

#[derive(Clone, Default)]
pub struct ViewNode {
    pub id: u32,
    pub hidden: bool,
    pub is_branch: bool,
    pub children: Vec<ViewNode>,
    pub geometry: Option<u32>,
    pub obj_flags: bool,
    pub obj_flags2: bool,
}

impl ViewNode {
    pub fn get_at(&self, i: usize) -> Option<&ViewNode> {
        self.children.get(i)
    }
    pub fn size(&self) -> usize {
        self.children.len()
    }
    pub fn as_node(&self) -> Option<&ViewNode> {
        if self.is_branch {
            Some(self)
        } else {
            None
        }
    }
}

#[derive(Clone, Default)]
pub struct RoomObj {
    pub id: u32,
    pub geometry: Option<u32>,
    pub flags: bool,
    pub flags2: bool,
}

#[derive(Clone, Default)]
pub struct Room {
    pub objects: Vec<RoomObj>,
}

#[derive(Clone, Default)]
pub struct PartitionInput {
    pub graph: ViewNode,
    pub interior_global: bool,
    pub graph_is_interior: bool,
    pub rooms: Vec<Room>,
    pub extra_objects: Vec<RoomObj>,
    pub extra_nodes: Vec<u32>,
    pub has_extra_source: bool,
}

pub trait PartitionSeam {
    fn cull_check(&mut self, geometry: Option<u32>) -> bool;
    fn visible_call(&mut self, obj: &RoomObj);
}

fn add_visible(
    fx: &mut dyn PartitionSeam,
    obj: &RoomObj,
    visible_count: &mut usize,
    left: &mut Vec<u32>,
    right: &mut Vec<u32>,
) {
    if !fx.cull_check(obj.geometry) {
        return;
    }
    if let Some(geometry) = obj.geometry {
        if obj.flags && obj.flags2 {
            fx.visible_call(obj);
        }
        if *visible_count % 2 == 1 {
            left.push(geometry);
        } else {
            right.push(geometry);
        }
        *visible_count += 1;
    }
}

/// The partition half of 0x006eb5e0. Returns (left, right, common).
pub fn partition(
    inp: &PartitionInput,
    fx: &mut dyn PartitionSeam,
) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
    let mut left: Vec<u32> = Vec::new();
    let mut right: Vec<u32> = Vec::new();
    let mut common: Vec<u32> = Vec::new();
    let graph = &inp.graph;
    if let Some(n) = graph.get_at(0) {
        if !n.hidden {
            common.push(n.id);
        }
    }
    if let Some(n) = graph.get_at(1) {
        if !n.hidden {
            common.push(n.id);
        }
    }
    let mut branch: Option<&ViewNode> = None;
    if let Some(n) = graph.get_at(2) {
        if !n.hidden {
            branch = n.as_node();
        }
    }
    if let Some(b) = branch {
        for i in 0..3 {
            if let Some(n) = b.get_at(i) {
                if !n.hidden {
                    left.push(n.id);
                }
            }
        }
    }
    let mut branch: Option<&ViewNode> = None;
    if let Some(n) = graph.get_at(3) {
        branch = n.as_node();
    }
    if !inp.interior_global {
        if let Some(b) = branch {
            if !b.hidden {
                for i in 0..b.size() {
                    if let Some(node2) = b.get_at(i) {
                        if let Some(section) = node2.as_node() {
                            if !section.hidden {
                                for j in 0..section.size() {
                                    if let Some(item) = section.get_at(j) {
                                        if let Some(nested) = item.as_node() {
                                            if !nested.hidden {
                                                let start = if j == 6 { 1 } else { 0 };
                                                for k in start..nested.size() {
                                                    if let Some(leaf) = nested.get_at(k) {
                                                        if !leaf.hidden {
                                                            if i % 2 == 1 {
                                                                left.push(leaf.id);
                                                            } else {
                                                                right.push(leaf.id);
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else if i % 2 == 1 {
                                            left.push(item.id);
                                        } else {
                                            right.push(item.id);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        if inp.graph_is_interior {
            if let Some(b) = branch {
                if let Some(n) = b.get_at(0) {
                    if !n.hidden {
                        right.push(n.id);
                    }
                }
                if let Some(n) = b.get_at(1) {
                    if !n.hidden {
                        left.push(n.id);
                    }
                }
                let mut inner: Option<&ViewNode> = None;
                if let Some(n) = b.get_at(2) {
                    inner = n.as_node();
                }
                if let Some(b2) = inner {
                    if !b2.hidden {
                        for outer in 0..b2.size() {
                            if let Some(node2) = b2.get_at(outer) {
                                if outer != 4 && outer != 0 {
                                    if let Some(section2) = node2.as_node() {
                                        if !section2.hidden {
                                            let start = if outer == 6 { 1 } else { 0 };
                                            for ci in start..section2.size() {
                                                if let Some(leaf2) = section2.get_at(ci) {
                                                    if !leaf2.hidden {
                                                        if ci % 2 == 1 {
                                                            left.push(leaf2.id);
                                                        } else {
                                                            right.push(leaf2.id);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            let mut cur: Option<&ViewNode> = None;
            if let Some(b) = branch {
                if let Some(n) = b.get_at(2) {
                    cur = n.as_node();
                }
            }
            if let Some(b2) = cur {
                if !b2.hidden {
                    let mut deep: Option<&ViewNode> = None;
                    if let Some(n) = b2.get_at(7) {
                        deep = n.as_node();
                    }
                    if let Some(b3) = deep {
                        for idx in 0..b3.size() {
                            if let Some(leaf3) = b3.get_at(idx) {
                                if !leaf3.hidden {
                                    if idx % 2 == 1 {
                                        left.push(leaf3.id);
                                    } else {
                                        right.push(leaf3.id);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut visible_count: usize = 0;
        for room in &inp.rooms {
            if !room.objects.is_empty() {
                for obj in &room.objects {
                    // Room objects carry no flags pair for the visible call in this sub-path;
                    // the flags-gated call applies below in the canon order for room objects.
                    add_visible_room(fx, obj, &mut visible_count, &mut left, &mut right);
                }
            }
        }
        if inp.graph_is_interior {
            for obj in &inp.extra_objects {
                if fx.cull_check(obj.geometry) {
                    if let Some(geometry) = obj.geometry {
                        if visible_count % 2 == 1 {
                            left.push(geometry);
                        } else {
                            right.push(geometry);
                        }
                        visible_count += 1;
                    }
                }
            }
        }
        if inp.has_extra_source {
            for id in &inp.extra_nodes {
                common.push(*id);
            }
        }
    }
    if let Some(n) = graph.get_at(4) {
        if !n.hidden {
            common.push(n.id);
        }
    }
    if let Some(n) = graph.get_at(5) {
        if !n.hidden {
            common.push(n.id);
        }
    }
    if let Some(n) = graph.get_at(6) {
        if !n.hidden {
            left.push(n.id);
        }
    }
    for tail in 7..graph.size() {
        if let Some(n) = graph.get_at(tail) {
            if !n.hidden {
                if tail % 2 == 1 {
                    left.push(n.id);
                } else {
                    right.push(n.id);
                }
            }
        }
    }
    (left, right, common)
}

fn add_visible_room(
    fx: &mut dyn PartitionSeam,
    obj: &RoomObj,
    visible_count: &mut usize,
    left: &mut Vec<u32>,
    right: &mut Vec<u32>,
) {
    add_visible(fx, obj, visible_count, left, right);
}

pub use crate::reatk_6e_b1d3::m11::{render_main_view, MainViewFx, MainViewSeam, MainViewState, PartitionFx};