//! 0x004a7ec0 radio-station reachability scan over the global station list.

pub struct Station {
    pub id: u32,
    pub disabled: bool,
    pub range_type: u32,
    pub radius: f32,
    pub worldspace: Option<u32>,
    pub exterior_worldspace: Option<u32>,
    pub has_exterior: bool,
    pub parent_cell: Option<u32>,
    pub direct_dist: f32,
    pub path_dist: f32,
    pub path_ok: bool,
    pub path_spaces: Vec<Option<u32>>,
    pub interior_path_ok: bool,
    pub interior_path_spaces: Vec<Option<u32>>,
}

pub struct Listener {
    pub worldspace: Option<u32>,
    pub parent_cell: Option<u32>,
}

/// Head-insert list with canon semantics: a float list ignores 0.0 values.
pub struct ScanOut {
    pub stations: Vec<u32>,
    pub distances: Vec<f32>,
}

pub fn scan_radio(
    listener: &Listener,
    listener_has_cell: bool,
    stations: &[Station],
    want_distances: bool,
    ev: &mut Vec<String>,
) -> ScanOut {
    let mut out = ScanOut { stations: Vec::new(), distances: Vec::new() };
    if !listener_has_cell {
        return out;
    }
    let ref_cell: Option<u32> = if listener.worldspace.is_none() { listener.parent_cell } else { None };
    for st in stations {
        let mut present = false;
        let mut distance: f32 = f32::MAX;
        if !st.disabled || listener.worldspace.is_none() {
            match st.range_type {
                0 => {
                    let ext_ws = if st.has_exterior { st.exterior_worldspace } else { st.worldspace };
                    if ext_ws.is_none() {
                        ev.push(format!("error:station {} not in exterior", st.id));
                    } else {
                        distance = if listener.worldspace.is_some() { st.direct_dist } else { st.path_dist };
                        if distance < st.radius { present = true; }
                    }
                }
                1 => { present = true; distance = -1.0; }
                2 => {
                    if st.worldspace.is_none() {
                        ev.push(format!("error:station {} worldspace unset", st.id));
                    } else if listener.worldspace.is_some() {
                        if listener.worldspace == st.worldspace { present = true; distance = -1.0; }
                    } else if st.path_ok {
                        present = true;
                        distance = -1.0;
                        for w in &st.path_spaces {
                            if let Some(w) = w {
                                if *w != st.worldspace.unwrap() { present = false; break; }
                            }
                        }
                    }
                }
                3 => {
                    if ref_cell.is_some() {
                        let same_cell = listener.parent_cell.is_some()
                            && listener.parent_cell == st.parent_cell;
                        if same_cell || st.interior_path_ok {
                            present = true;
                            distance = -1.0;
                            let spaces: &[Option<u32>] = if same_cell { &[] } else { &st.interior_path_spaces };
                            for w in spaces {
                                if w.is_some() { present = false; break; }
                            }
                        }
                    }
                }
                4 => {
                    if listener.parent_cell.is_some() && listener.parent_cell == st.parent_cell {
                        present = true;
                        distance = -1.0;
                    }
                }
                _ => {}
            }
            if present {
                out.stations.insert(0, st.id);
                if want_distances && distance != 0.0 {
                    out.distances.insert(0, distance);
                }
            }
        }
    }
    out
}
