//! Module b05: watch-list maintenance (v007f2f90) and full-screen quad
//! emission (v007fa0a0).

// ---- v007f2f90: maintain the watch list. First pass: any entry whose
// actor's current watch target exists and differs from the recorded target
// fires the changed seam and marks the list changed. Second pass: entries
// older than 2000 ticks are examined - past the timeout seam (seconds x
// 1000 plus entry time, compared in float) they are removed fast (modeled
// as swap-remove) and the index stays; an invalid target (disabled, flag 5,
// dead, or deleted seam flags) is cleared; a combating watcher whose
// process data seam is missing or empty skips the entry; a watcher whose
// current target differs from the recorded one skips it; otherwise the
// entry reset seam runs and the list is marked changed. A changed list
// fires the entries-changed seam at the end.
#[derive(Clone)]
pub struct WatchTarget {
    pub id: u32,
    pub disabled: bool,
    pub flag5: bool,
    pub dead: bool,
    pub deleted: bool,
}

#[derive(Clone)]
pub struct WatchEntry {
    pub has_actor: bool,
    pub target: Option<WatchTarget>,
    pub current: Option<u32>,
    pub watcher_combat: bool,
    pub time: u32,
}

pub fn v007f2f90(
    entries: &mut Vec<WatchEntry>,
    now: u32,
    now_second: u32,
    timeout_seconds: f32,
    has_process: bool,
    process_data_count: Option<i32>,
    log: &mut Vec<String>,
) {
    let mut changed = false;
    let count = entries.len();
    for i in 0..count {
        let e = &entries[i];
        if e.has_actor {
            if let (Some(t), Some(cur)) = (&e.target, e.current) {
                if cur != t.id {
                    log.push("on_target_changed".into());
                    changed = true;
                }
            }
        }
    }
    let mut total = entries.len() as i32;
    let mut j: i32 = 0;
    while j < total {
        let idx = j as usize;
        let e = entries[idx].clone();
        if now > e.time + 2000 {
            if (now_second as f32) > timeout_seconds * 1000.0 + (e.time as f32) {
                entries.swap_remove(idx);
                total -= 1;
                changed = true;
                continue;
            }
            if let Some(t) = &e.target {
                if t.disabled || t.flag5 || t.dead || t.deleted {
                    entries[idx].target = None;
                    changed = true;
                    j += 1;
                    continue;
                }
            }
            if e.has_actor {
                if e.watcher_combat && has_process {
                    match process_data_count {
                        None => {
                            j += 1;
                            continue;
                        }
                        Some(c) if c <= 0 => {
                            j += 1;
                            continue;
                        }
                        _ => {}
                    }
                }
                if let Some(t) = &e.target {
                    if e.current != Some(t.id) {
                        j += 1;
                        continue;
                    }
                }
            }
            changed = true;
            log.push(format!("reset:{}", idx));
        }
        j += 1;
    }
    if changed {
        log.push("on_entries_changed".into());
    }
}

// ---- v007fa0a0: emit a full-screen textured quad. Vertex 0 is
// (x, y, 0, rhw 1, u 0, v 0); vertex 1 copies it with y = height*scaleY + y
// and v = 1; vertex 2 copies it with x = width*scaleX + x and u = 1;
// vertex 3 copies vertex 2 with vertex 1's y and v = 1. The device seam
// sequence is: stage state, texture clear, save declaration, set FVF
// 0x104, draw primitive type 5 with 2 primitives and a 24-byte vertex
// stride (six floats), clear FVF, restore declaration, commit state.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct VertexA0 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rhw: f32,
    pub u: f32,
    pub v: f32,
}

pub fn v007fa0a0(
    x: f32,
    y: f32,
    scale_x: f32,
    scale_y: f32,
    width: i32,
    height: i32,
    log: &mut Vec<String>,
) -> [VertexA0; 4] {
    let mut verts = [VertexA0::default(); 4];
    verts[0] = VertexA0 { x, y, z: 0.0, rhw: 1.0, u: 0.0, v: 0.0 };
    verts[1] = verts[0];
    verts[1].y = height as f32 * scale_y + y;
    verts[1].v = 1.0;
    verts[2] = verts[0];
    verts[2].x = width as f32 * scale_x + x;
    verts[2].u = 1.0;
    verts[3] = verts[2];
    verts[3].y = verts[1].y;
    verts[3].v = 1.0;
    log.push("set_stage:0:1".into());
    log.push("set_texture:0:0".into());
    log.push("get_decl".into());
    log.push("set_fvf:0x104".into());
    log.push("draw:5:2:24".into());
    log.push("set_fvf:0".into());
    log.push("set_decl".into());
    log.push("commit".into());
    verts
}
