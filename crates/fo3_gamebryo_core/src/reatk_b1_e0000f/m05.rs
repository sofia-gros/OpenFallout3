//! 0x004e1370: attach a reference's 3D into the cell graph.
//! Trace notes: marker bases and a default-node parent return at once.
//! The "enabled" flag needs the global setting on, no linked extra, and
//! a base type outside {42,43,44,45,51,81}. The linked phase marks the
//! false-candidate visited before trying it but the true-candidate only
//! after trying it (canon asymmetry, preserved). The map phase skips
//! non-scene nodes when attachment is only forced. The plane phase
//! selects a plane only when exactly one plane contains the 3D; two or
//! more take the detach branch. The fallback default node differs for
//! actors. A trailing extra is removed from the graph when present and
//! no linked extra exists.

use std::collections::VecDeque;

pub struct LinkItem {
    pub owner: bool,
    pub cand_false: Option<i32>,
    pub cand_true: Option<i32>,
}

pub struct MapEntry {
    pub key: Option<i32>,
    pub node: bool,
    pub visited: bool,
    pub scene_node: bool,
    pub owner: bool,
    pub matches_owner: bool,
    pub other_target: bool,
    pub matches2: bool,
}

pub struct AttachState {
    pub ref_present: bool,
    pub has_3d: bool,
    pub base_marker: bool,
    pub parent_default: bool,
    pub setting: bool,
    pub has_linked: bool,
    pub base_type: u8,
    pub is_player: bool,
    pub force: bool,
    pub skip: bool,
    pub linked: Option<i32>,
    pub try_results: VecDeque<bool>,
    pub links: Vec<LinkItem>,
    pub map_entries: Vec<MapEntry>,
    pub planes: VecDeque<bool>,
    pub loading: bool,
    pub is_actor: bool,
    pub tail_extra: bool,
    pub events: Vec<String>,
    pub n_flag: bool,
}

fn try_attach(s: &mut AttachState, target: i32) -> bool {
    s.events.push(format!("try_attach:{}", target));
    s.try_results.pop_front().unwrap_or(false)
}

pub fn attach_3d(s: &mut AttachState) {
    if !s.ref_present || !s.has_3d {
        return;
    }
    if s.base_marker || s.parent_default {
        return;
    }
    let mut enabled = false;
    if s.setting && !s.has_linked {
        match s.base_type {
            42 | 43 | 44 | 45 | 51 | 81 => {}
            _ => enabled = true,
        }
    }
    if enabled || s.force {
        let mut success = false;
        s.n_flag = false;
        if let Some(linked) = s.linked {
            if !s.skip {
                s.events.push(format!("mark_visited:{}", linked));
                success = try_attach(s, linked);
                if !success {
                    for i in 0..s.links.len() {
                        if s.links[i].owner {
                            if let Some(cand) = s.links[i].cand_false {
                                s.events.push(format!("mark_visited:{}", cand));
                                success = try_attach(s, cand);
                            }
                            if !success {
                                if let Some(cand) = s.links[i].cand_true {
                                    success = try_attach(s, cand);
                                    s.events.push(format!("mark_visited:{}", cand));
                                }
                            }
                        }
                    }
                }
            }
        }
        for e in 0..s.map_entries.len() {
            if success {
                break;
            }
            let (key, node, visited, scene_node, owner, m_owner, other, m2) = {
                let en = &s.map_entries[e];
                (en.key, en.node, en.visited, en.scene_node, en.owner, en.matches_owner, en.other_target, en.matches2)
            };
            if let Some(k) = key {
                if node && !visited {
                    if !enabled && s.force && !scene_node {
                        continue;
                    }
                    if owner {
                        if m_owner && !s.force {
                            if other {
                                s.events.push("attach_other_target".to_string());
                                success = true;
                                s.events.push(format!("mark_cell:{}", k));
                            }
                        } else if scene_node {
                            if try_attach(s, k) {
                                success = true;
                                break;
                            }
                        } else if m2 {
                            s.events.push("queue_graph".to_string());
                            s.events.push("graph_remove_3d".to_string());
                        }
                    }
                }
            }
        }
        if !success && !s.n_flag {
            let mut selected = false;
            let mut p = false;
            let mut any = false;
            while !p {
                let contains = match s.planes.pop_front() {
                    Some(c) => c,
                    None => break,
                };
                if contains {
                    if !any {
                        any = true;
                        selected = true;
                    } else {
                        selected = false;
                        p = true;
                    }
                }
            }
            if selected {
                s.events.push("graph_remove_3d".to_string());
                if !s.loading {
                    s.events.push("plane_attach".to_string());
                } else {
                    s.events.push("detach_ref_plane".to_string());
                }
                success = true;
            } else if p {
                if !s.parent_default && !s.is_actor {
                    s.events.push("graph_detach_3d".to_string());
                    // parent detach modelled by the graph_detach event;
                    // the canon's inner actor branch is unreachable here.
                }
                success = true;
            }
            if !success {
                if s.is_actor {
                    if !s.loading {
                        s.events.push("attach_default_actor".to_string());
                    } else {
                        s.events.push("detach_ref_default_actor".to_string());
                    }
                } else if !s.loading {
                    s.events.push("attach_default_node".to_string());
                } else {
                    s.events.push("detach_ref_default_node".to_string());
                }
            }
        }
    }
    if s.tail_extra && !s.has_linked {
        s.events.push("graph_remove_extra".to_string());
    }
}
