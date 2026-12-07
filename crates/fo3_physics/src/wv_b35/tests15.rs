use crate::wv_b35::m15::*;

#[test]
fn filter_keeps_zero_w() {
    let mut data = vec![[1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 1.0], [3.0, 0.0, 0.0, 0.0]];
    let mut events = Vec::new();
    filter_zero_w(&mut data, 16, &mut events);
    assert_eq!(data.len(), 2);
    assert_eq!(data[1][0], 3.0);
}

#[test]
fn merge_keeps_best() {
    let first = vec![Candidate { node: 1, score: 10.0 }, Candidate { node: 2, score: 30.0 }];
    let second = vec![Candidate { node: 9, score: 12.0 }];
    let mut output = Vec::new();
    merge_candidates(5.0, 100, 200, 1.0, &first, &second, &mut output);
    assert_eq!(output.len(), 2);
    assert_eq!(output[0], PairResult { left: 1, right: 200, tag: 100, score: 1.0 });
    let mut output2 = Vec::new();
    merge_candidates(5.0, 100, 200, 1.0, &first, &second, &mut output2);
    merge_candidates(5.0, 100, 200, 3.0, &first, &second, &mut output2);
    assert_eq!(output2[0].score, 3.0);
}

#[test]
fn compaction() {
    let mut triangles = vec![[0u16, 1, 2, 0], [2, 0, 1, 0]];
    let mut verts = vec![[1.0, 0.0, 0.0, 0.0], [2.0, 0.0, 0.0, 0.0], [3.0, 0.0, 0.0, 0.0]];
    let mut events = Vec::new();
    compact_vertices(&mut triangles, &mut verts, 16, &mut events);
    assert_eq!(verts.len(), 2);
    assert_eq!(triangles[0][0], 0);
    assert_eq!(triangles[1][0], 1);
    assert_eq!(verts[0][3], 0.0);
}

#[test]
fn transfer_and_extract() {
    let src = vec![
        TransferEntry { u0: 0, u2: 1, u4: 0, kind: 1 },
        TransferEntry { u0: 0, u2: 0, u4: 0, kind: 7 },
        TransferEntry { u0: 0, u2: 0, u4: 1, kind: 2 },
    ];
    let mut dst = Vec::new();
    let mut remap = Vec::new();
    transfer_entries(&src, &mut dst, &mut remap);
    assert_eq!(remap, vec![0, 0xffff, 1]);
    assert_eq!(dst.len(), 2);
    assert_eq!(dst[0].u2, 0xffff);
    let data = vec![(0x12345u32, 2u16), (7, 1), (8, 0)];
    let nodes = vec![[10u16, 0, 2, 0], [11, 0, 0, 0], [12, 0, 1, 0]];
    let mut out = Vec::new();
    let mut events = Vec::new();
    extract_triangles(&data, &nodes, &mut out, 16, &mut events);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0], [0x2345, 11, 12]);
}
