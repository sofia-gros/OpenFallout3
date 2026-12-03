//! NAVM グループ降下ウォークの合成レイアウトテスト。
//!
//! 実データの NAVM は CELL トップグループ → ブロック (type 4/2) →
//! サブブロック (type 5/3) → CELL → セル子グループ (type 6) →
//! 一時/永続子グループ (type 9/8) の奥に格納される。旧ウォークは
//! ブロックグループを丸ごとスキップし実データで 0 件になった。
//! 本テストはその階層を再現し、全経路で NAVM に到達できることを固定する。

use fo3_esm::types::FormId;
use fo3_esm::EsmReader;
use std::io::Cursor;

fn subrec(sig: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(sig);
    v.extend_from_slice(&(data.len() as u16).to_le_bytes());
    v.extend_from_slice(data);
    v
}

fn record(sig: &[u8; 4], form_id: u32, data: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(sig);
    v.extend_from_slice(&(data.len() as u32).to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes()); // flags
    v.extend_from_slice(&form_id.to_le_bytes());
    v.extend_from_slice(&0u32.to_le_bytes()); // vc_info
    v.extend_from_slice(&15u16.to_le_bytes()); // form_version
    v.extend_from_slice(&0u16.to_le_bytes()); // vc_info2
    v.extend_from_slice(data);
    v
}

fn group(label: &[u8; 4], group_type: i32, children: &[u8]) -> Vec<u8> {
    let size = (24 + children.len()) as u32;
    let mut v = Vec::new();
    v.extend_from_slice(b"GRUP");
    v.extend_from_slice(&size.to_le_bytes());
    v.extend_from_slice(label);
    v.extend_from_slice(&group_type.to_le_bytes());
    v.extend_from_slice(&0u16.to_le_bytes()); // stamp
    v.extend_from_slice(&0u16.to_le_bytes()); // unknown1
    v.extend_from_slice(&0u16.to_le_bytes()); // version
    v.extend_from_slice(&0u16.to_le_bytes()); // unknown2
    v.extend_from_slice(children);
    v
}

fn navm_record(form_id: u32, edid: &str, cell: u32) -> Vec<u8> {
    let mut data = Vec::new();
    let mut edid_bytes = edid.as_bytes().to_vec();
    edid_bytes.push(0);
    data.extend(subrec(b"EDID", &edid_bytes));
    data.extend(subrec(b"NVER", &5u32.to_le_bytes()));
    let mut data_sub = Vec::new();
    data_sub.extend_from_slice(&cell.to_le_bytes());
    data_sub.extend_from_slice(&[0u8; 20]);
    data.extend(subrec(b"DATA", &data_sub));
    let mut nvvx = Vec::new();
    for f in [1.0f32, 2.0, 3.0] {
        nvvx.extend_from_slice(&f.to_le_bytes());
    }
    data.extend(subrec(b"NVVX", &nvvx));
    let mut nvtr = Vec::new();
    for i in [0i16, 0, 0] {
        nvtr.extend_from_slice(&i.to_le_bytes());
    }
    for i in [-1i16, -1, -1] {
        nvtr.extend_from_slice(&i.to_le_bytes());
    }
    nvtr.extend_from_slice(&0u32.to_le_bytes());
    data.extend(subrec(b"NVTR", &nvtr));
    record(b"NAVM", form_id, &data)
}

fn cell_with_child_navm(
    cell_id: u32,
    block_type: i32,
    subblock_type: i32,
    child_group_type: i32,
    navm: Vec<u8>,
) -> Vec<u8> {
    let child_group = group(&cell_id.to_le_bytes(), child_group_type, &navm);
    let children = group(&cell_id.to_le_bytes(), 6, &child_group);
    let cell_rec = record(b"CELL", cell_id, &subrec(b"EDID", b"TestCell\0"));
    let mut subblock_inner = cell_rec;
    subblock_inner.extend_from_slice(&children);
    let subblock = group(&[0, 0, 0, 0], subblock_type, &subblock_inner);
    group(&[0, 0, 0, 0], block_type, &subblock)
}

#[test]
fn navmeshes_found_through_cell_group_hierarchy() {
    // TES4 ヘッダー (HEDR のみ)
    let mut hedr = Vec::new();
    hedr.extend_from_slice(&0.94f32.to_le_bytes());
    hedr.extend_from_slice(&0i32.to_le_bytes());
    hedr.extend_from_slice(&0u32.to_le_bytes());
    let tes4 = record(b"TES4", 0, &subrec(b"HEDR", &hedr));

    // 無関係なトップレベルグループ: スキップしても後続の走査が壊れないこと
    let gmst_inner = record(b"GMST", 0x1, &subrec(b"EDID", b"sTest\0"));
    let gmst_group = group(b"GMST", 0, &gmst_inner);

    // 屋外経路: block(4) -> sub-block(5) -> children(6) -> temporary(9)
    let exterior = cell_with_child_navm(0x2000, 4, 5, 9, navm_record(0x1001, "ExteriorNav", 0x2000));
    // 屋内経路: block(2) -> sub-block(3) -> children(6) -> persistent(8)
    let interior = cell_with_child_navm(0x2001, 2, 3, 8, navm_record(0x1003, "InteriorNav", 0x2001));
    let mut cell_top_inner = exterior;
    cell_top_inner.extend_from_slice(&interior);
    let cell_top = group(b"CELL", 0, &cell_top_inner);

    // トップレベル NAVM グループ直下
    let navm_top = group(b"NAVM", 0, &navm_record(0x1002, "TopNav", 0));

    let mut bytes = Vec::new();
    bytes.extend(tes4);
    bytes.extend(gmst_group);
    bytes.extend(cell_top);
    bytes.extend(navm_top);

    let mut reader = EsmReader::new(Cursor::new(bytes)).expect("reader");
    let map = reader.read_all_navmeshes_map().expect("walk");

    assert_eq!(map.len(), 3, "全経路の NAVM が見つかること");
    let nested = map.get(&FormId(0x1001)).expect("exterior navm");
    assert_eq!(nested.editor_id, "ExteriorNav");
    assert_eq!(nested.cell_form_id, Some(FormId(0x2000)));
    assert_eq!(nested.vertices.len(), 1);
    assert_eq!(nested.triangles.len(), 1);
    assert_eq!(nested.version, Some(5));
    let interior = map.get(&FormId(0x1003)).expect("interior navm");
    assert_eq!(interior.editor_id, "InteriorNav");
    assert!(map.contains_key(&FormId(0x1002)), "top-level navm");
}
