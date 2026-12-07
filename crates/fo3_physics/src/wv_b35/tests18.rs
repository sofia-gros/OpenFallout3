use crate::wv_b35::m18::*;

fn edge(vertex: u16, twin: u16, next: u16, flags: u16) -> MergeEdge {
    MergeEdge { vertex, twin, next, flags }
}

#[test]
fn merge_stitches() {
    let mesh_a = vec![edge(10, 0, 1, 0), edge(11, 0, 0, 0)];
    let mesh_b = vec![edge(20, 0, 1, 0), edge(21, 0, 0, 0)];
    let mut recs = vec![MergeRec { e0_mesh: 0, e1_mesh: 0, ..Default::default() }];
    let mut out: Vec<MergeEdge> = Vec::new();
    let transfer = |mesh: &[MergeEdge], out: &mut Vec<MergeEdge>| -> Vec<u16> {
        let mut map = Vec::new();
        for entry in mesh {
            map.push(out.len() as u16);
            out.push(*entry);
        }
        map
    };
    let mut events = Vec::new();
    mesh_merge(&mesh_a, &mesh_b, &mut recs, &mut out, &transfer, &mut events);
    assert_eq!(recs[0].s8, 10);
    assert_eq!(recs[0].sc, 11);
    assert_eq!(recs[0].se, 20);
    // 4 transferred + cur + next + third
    assert_eq!(out.len(), 7);
    assert!(events.contains(&"destroy_maps"));
}

#[test]
fn merge_empty() {
    let mesh_a = vec![edge(1, 0, 0, 0)];
    let mut recs: Vec<MergeRec> = Vec::new();
    let mut out = Vec::new();
    let transfer = |mesh: &[MergeEdge], out: &mut Vec<MergeEdge>| -> Vec<u16> {
        mesh.iter().map(|entry| {
            out.push(*entry);
            (out.len() - 1) as u16
        }).collect()
    };
    let mut events = Vec::new();
    mesh_merge(&mesh_a, &mesh_a, &mut recs, &mut out, &transfer, &mut events);
    assert_eq!(out.len(), 2);
}
