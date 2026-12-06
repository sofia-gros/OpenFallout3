use crate::reatk_b1_5a0000a::mod_c_005ba8d0::*;

#[test]
fn ba8d0_ctor() {
    assert_eq!(navmesh_construct(), NavMeshState {
        form_type: 0x43, cell_present: false, pov_buckets: 37, obstacle_buckets: 37, trailing: 0,
    });
}
