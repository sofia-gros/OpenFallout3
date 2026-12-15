//! # Rapier3D バックエンドモジュール

pub mod adapter;
pub mod character;
pub mod ragdoll;
pub mod world;

pub use adapter::{collision_shape_to_rapier, rigid_body_data_to_rapier};
pub use ragdoll::{RagdollBoneDef, RagdollBuildParams, RagdollInstance};
pub use character::{
    calculate_character_movement, CharacterMovementInput, RapierCharacterController,
    CHARACTER_MAX_VELOCITY_DELTA, CHARACTER_MOVEMENT_GAIN,
};
pub use world::{RapierPhysicsWorld, WORLD_GRAVITY_Z};
