//! Physics type-code getters: small free functions in the
//! physics layer whose whole body is a single return of an
//! integer constant. In the original these are the per-class
//! constant getters (constraint-data type codes, phantom type
//! codes and similar registration constants); each one ignores
//! any arguments it is declared with and returns its constant
//! exactly as written in the original body.

/// Memory-system query stub: both arguments are ignored and the
/// result is always 1.
pub fn memory_system_query_result(_a: i32, _b: i32) -> i32 {
    1
}

/// Tri-sampled heightfield collection: the argument is ignored
/// and the result is always 0.
pub fn tri_sampled_heightfield_collection_code_for(_arg: i32) -> i32 {
    0
}

/// Tri-sampled heightfield collection: the result is always 0.
pub fn tri_sampled_heightfield_collection_code() -> i32 {
    0
}

/// Shape buffer query: the buffer pointer and size are ignored
/// and the result is always -1.
pub fn shape_buffer_query_result(_buffer: usize, _size: i32) -> i32 {
    -1
}

/// Twin shape buffer query (a second, identical body in the
/// same unit): the buffer pointer and size are ignored and the
/// result is always -1.
pub fn shape_buffer_query_result_twin(_buffer: usize, _size: i32) -> i32 {
    -1
}

/// Shape container: the argument is ignored and the result is
/// always 0.
pub fn shape_container_code_for(_arg: i32) -> i32 {
    0
}

/// Bounding-volume shape: the argument is ignored and the
/// result is always -1.
pub fn bv_shape_code_for(_arg: i32) -> i32 {
    -1
}

/// Ball-and-socket constraint data type code: 0.
pub fn ball_and_socket_constraint_data_type_code() -> i32 {
    0
}

/// Point-to-path constraint data type code: 3.
pub fn point_to_path_constraint_data_type_code() -> i32 {
    3
}

/// Point-to-plane constraint data type code: 14.
pub fn point_to_plane_constraint_data_type_code() -> i32 {
    14
}

/// Prismatic constraint data type code: 6.
pub fn prismatic_constraint_data_type_code() -> i32 {
    6
}

/// Rotational constraint data type code: 16.
pub fn rotational_constraint_data_type_code() -> i32 {
    16
}

/// Wheel constraint data type code: 9.
pub fn wheel_constraint_data_type_code() -> i32 {
    9
}

/// Breakable constraint data type code: 12.
pub fn breakable_constraint_data_type_code() -> i32 {
    12
}

/// Hinge-limits chain data type code: 18.
pub fn hinge_limits_data_type_code() -> i32 {
    18
}

/// Constraint-chain instance action: both arguments are ignored
/// and the result is always 0.
pub fn constraint_chain_instance_action_result(_arg0: i32, _arg1: i32) -> i32 {
    0
}

/// Powered chain data type code: 102.
pub fn powered_chain_data_type_code() -> i32 {
    102
}

/// Ragdoll-limits chain data type code: 19.
pub fn ragdoll_limits_data_type_code() -> i32 {
    19
}

/// Stiff-spring chain data type code: 100.
pub fn stiff_spring_chain_data_type_code() -> i32 {
    100
}

/// Simple contact constraint data type code: 11.
pub fn simple_contact_constraint_data_type_code() -> i32 {
    11
}

/// Simple contact constraint data: the argument is ignored and
/// the result is always 0.
pub fn simple_contact_constraint_data_code_for(_arg: i32) -> i32 {
    0
}

/// Pulley constraint data type code: 15.
pub fn pulley_constraint_data_type_code() -> i32 {
    15
}

/// AABB phantom type code: 0.
pub fn aabb_phantom_type_code() -> i32 {
    0
}

/// Caching shape phantom type code: 2.
pub fn caching_shape_phantom_type_code() -> i32 {
    2
}

/// Simple shape phantom type code: 1.
pub fn simple_shape_phantom_type_code() -> i32 {
    1
}

/// Default TOI resource manager: the argument is ignored and
/// the result is always 0.
pub fn default_toi_resource_manager_result(_arg: i32) -> i32 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_codes_match_constants() {
        assert_eq!(memory_system_query_result(5, 9), 1);
        assert_eq!(tri_sampled_heightfield_collection_code_for(3), 0);
        assert_eq!(tri_sampled_heightfield_collection_code(), 0);
        assert_eq!(shape_buffer_query_result(0, 0), -1);
        assert_eq!(shape_buffer_query_result_twin(0, 0), -1);
        assert_eq!(shape_container_code_for(1), 0);
        assert_eq!(bv_shape_code_for(1), -1);
        assert_eq!(ball_and_socket_constraint_data_type_code(), 0);
        assert_eq!(point_to_path_constraint_data_type_code(), 3);
        assert_eq!(point_to_plane_constraint_data_type_code(), 14);
        assert_eq!(prismatic_constraint_data_type_code(), 6);
        assert_eq!(rotational_constraint_data_type_code(), 16);
        assert_eq!(wheel_constraint_data_type_code(), 9);
        assert_eq!(breakable_constraint_data_type_code(), 12);
        assert_eq!(hinge_limits_data_type_code(), 18);
        assert_eq!(constraint_chain_instance_action_result(1, 2), 0);
        assert_eq!(powered_chain_data_type_code(), 102);
        assert_eq!(ragdoll_limits_data_type_code(), 19);
        assert_eq!(stiff_spring_chain_data_type_code(), 100);
        assert_eq!(simple_contact_constraint_data_type_code(), 11);
        assert_eq!(simple_contact_constraint_data_code_for(7), 0);
        assert_eq!(pulley_constraint_data_type_code(), 15);
        assert_eq!(aabb_phantom_type_code(), 0);
        assert_eq!(caching_shape_phantom_type_code(), 2);
        assert_eq!(simple_shape_phantom_type_code(), 1);
        assert_eq!(default_toi_resource_manager_result(4), 0);
    }
}
