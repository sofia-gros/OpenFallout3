// ---------- 0x005ba8d0 ----------
#[derive(PartialEq, Debug)]
pub struct NavMeshState {
    pub form_type: u8,
    pub cell_present: bool,
    pub pov_buckets: u32,
    pub obstacle_buckets: u32,
    pub trailing: u32,
}

pub fn navmesh_construct() -> NavMeshState {
    NavMeshState {
        form_type: 0x43,
        cell_present: false,
        pov_buckets: 37,
        obstacle_buckets: 37,
        trailing: 0,
    }
}

