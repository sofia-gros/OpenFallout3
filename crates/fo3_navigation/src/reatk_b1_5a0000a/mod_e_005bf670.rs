// ---------- 0x005bf670 ----------
pub struct InfoEntry {
    pub first: Vec<u32>,
    pub second: Vec<u32>,
    pub mesh_present: bool,
    pub mesh_edges: Vec<u32>, // edge owners
}

pub fn remove_info_entries(id: u32, infos: &mut [InfoEntry], events: &mut Vec<String>) {
    if id == 0 {
        return;
    }
    events.push("clear_map".into());
    for info in infos.iter_mut() {
        let mut first_count = info.first.len() as i32;
        let mut second_count = info.second.len() as i32;
        let mut j: i32 = 0;
        while j < first_count + second_count {
            let entry = if j < first_count {
                info.first[j as usize]
            } else {
                info.second[(j - first_count) as usize]
            };
            if entry == id {
                if !info.mesh_present {
                    events.push("resolve_mesh".into());
                    info.mesh_present = true;
                }
                events.push("set_altered:true".into());
                let mut k: i32 = 0;
                while (k as usize) < info.mesh_edges.len() {
                    if info.mesh_edges[k as usize] == id {
                        info.mesh_edges.remove(k as usize);
                        events.push(format!("remove_edge:{k}"));
                        k -= 1;
                    }
                    k += 1;
                }
                if j < first_count {
                    info.first.remove(j as usize);
                    first_count -= 1;
                } else {
                    info.second.remove((j - first_count) as usize);
                    second_count -= 1;
                }
                j -= 1;
            }
            j += 1;
        }
    }
}

