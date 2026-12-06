//! Tests for band_g. Expected values derived in MAPPING.md (band G).
use crate::band_g::*;

#[derive(Default)]
struct SkinMock {
    calls: Vec<String>,
    geom_triangles: u16,
    provider_object: u32,
    is_kind: bool,
    bone_count_value: i32,
    bones_value: Vec<u32>,
    build_result: bool,
    destroyed: Vec<u32>,
    skin_entries: Vec<PaletteEntry>,
    local_scale_seen: f32,
    property_float: Option<f32>,
    property_node: Option<u32>,
}
impl SkinSeams for SkinMock {
    fn create_geometry(&mut self, _v: u16, t: u16) -> u32 {
        self.geom_triangles = t;
        50
    }
    fn name_geometry(&mut self, _g: u32) {
        self.calls.push("name".into());
    }
    fn create_property(&mut self) -> u32 {
        60
    }
    fn attach_property(&mut self, _g: u32, _p: u32) {
        self.calls.push("attach_prop".into());
    }
    fn set_property_float(&mut self, _p: u32, v: f32) {
        self.property_float = Some(v);
    }
    fn provider_first_object(&mut self) -> u32 {
        self.provider_object
    }
    fn object_is_skin_kind(&mut self, _o: u32) -> bool {
        self.is_kind
    }
    fn set_property_node(&mut self, _p: u32, n: u32) {
        self.property_node = Some(n);
    }
    fn bone_count(&mut self) -> i32 {
        self.bone_count_value
    }
    fn root_parent_to_skin(&mut self) -> Transform {
        Transform::default()
    }
    fn bones(&mut self) -> Vec<u32> {
        self.bones_value.clone()
    }
    fn root_parent(&mut self) -> u32 {
        70
    }
    fn create_skin_data(&mut self, _b: i32, _p: u32, _t: Transform) -> u32 {
        80
    }
    fn create_skin(
        &mut self,
        _d: u32,
        _r: u32,
        _b: &[u32],
        entries: &[PaletteEntry],
    ) -> u32 {
        self.skin_entries = entries.to_vec();
        90
    }
    fn create_partition(&mut self) -> u32 {
        100
    }
    fn partition_build(&mut self, _p: u32, _g: u32, _d: u32) -> bool {
        self.build_result
    }
    fn geometry_model(&mut self, g: u32) -> u32 {
        g
    }
    fn assign_skin_partition(&mut self, _s: u32, _p: u32) {
        self.calls.push("assign_part".into());
    }
    fn set_geometry_skin(&mut self, _g: u32, _s: u32) {
        self.calls.push("set_skin".into());
    }
    fn destroy(&mut self, o: u32) {
        self.destroyed.push(o);
    }
    fn source_transform(&mut self) -> Transform {
        let mut t = Transform::default();
        t.scale = -2.5;
        t
    }
    fn source_world_transform(&mut self) -> Transform {
        Transform::default()
    }
    fn set_geometry_transform(&mut self, _g: u32, local: Transform, _w: Transform) {
        self.local_scale_seen = local.scale;
        self.calls.push("set_xform".into());
    }
    fn update_geometry(&mut self, _g: u32) {
        self.calls.push("update".into());
    }
    fn refresh_geometry(&mut self, _g: u32) {
        self.calls.push("refresh".into());
    }
    fn mark_geometry(&mut self, _g: u32) {
        self.calls.push("mark".into());
    }
}

fn owner() -> SkinOwner {
    SkinOwner {
        bitfield: 0,
        geometry: 0,
        source: 33,
        stored_source: 0,
    }
}

#[test]
fn skin_bitfield_palette() {
    let mut o = owner();
    o.bitfield = 0b1010;
    let mut m = SkinMock {
        build_result: true,
        ..Default::default()
    };
    build_skinned_geometry(&mut o, 10, 9, None, None, 0, &mut m);
    assert_eq!(m.geom_triangles, 3);
    assert_eq!(
        m.skin_entries,
        [
            PaletteEntry {
                a: 1,
                b: 1,
                index: 0
            },
            PaletteEntry {
                a: 1,
                b: 1,
                index: 2
            }
        ]
    );
    assert_eq!(m.local_scale_seen, 2.5);
    assert_eq!(o.geometry, 50);
    assert_eq!(o.stored_source, 33);
    assert_eq!(m.property_float, Some(1.0));
}

#[test]
fn skin_partition_and_palette() {
    let mut o = owner();
    let mut m = SkinMock::default();
    build_skinned_geometry(
        &mut o,
        10,
        9,
        Some(PartitionInfo { id: 100, count: 3 }),
        Some(&[7, 8, 9]),
        0,
        &mut m,
    );
    assert_eq!(
        m.skin_entries,
        [
            PaletteEntry {
                a: 1,
                b: 1,
                index: 7
            },
            PaletteEntry {
                a: 1,
                b: 1,
                index: 8
            },
            PaletteEntry {
                a: 1,
                b: 1,
                index: 9
            }
        ]
    );
    assert!(m.calls.iter().any(|c| c == "assign_part"));
    assert!(m.calls.iter().any(|c| c == "set_skin"));
    assert!(m.destroyed.is_empty());
}

#[test]
fn skin_build_fail_destroys() {
    let mut o = owner();
    let mut m = SkinMock {
        build_result: false,
        ..Default::default()
    };
    build_skinned_geometry(&mut o, 10, 9, None, None, 0, &mut m);
    assert_eq!(m.destroyed, [100, 90]);
    assert!(!m.calls.iter().any(|c| c == "set_skin"));
    // transforms and owner fields still set
    assert!(m.calls.iter().any(|c| c == "set_xform"));
    assert_eq!(o.geometry, 50);
}

#[test]
fn skin_provider_kind_sets_node() {
    let mut o = owner();
    let mut m = SkinMock {
        build_result: true,
        provider_object: 44,
        is_kind: true,
        ..Default::default()
    };
    build_skinned_geometry(&mut o, 10, 9, None, None, 0, &mut m);
    assert_eq!(m.property_node, Some(44));
}

#[test]
fn skin_provider_not_kind() {
    let mut o = owner();
    let mut m = SkinMock {
        build_result: true,
        provider_object: 44,
        is_kind: false,
        ..Default::default()
    };
    build_skinned_geometry(&mut o, 10, 9, None, None, 0, &mut m);
    assert_eq!(m.property_node, None);
}
