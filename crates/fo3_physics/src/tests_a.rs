use crate::band_a::*;
use crate::common::{Quat, QsTransform, Vec4};

fn id_qs(t: Vec4) -> QsTransform {
    QsTransform {
        translation: t,
        rotation: Quat::new(0.0, 0.0, 0.0, 1.0),
        scale: Vec4::new(1.0, 1.0, 1.0, 1.0),
    }
}

fn base_pose() -> Pose {
    let mut p = Pose::default();
    p.parents = vec![-1, 0, 1];
    p.lock_translation = vec![false; 3];
    p.reference_translation = vec![Vec4::default(); 3];
    p.local_pose = vec![QsTransform::default(); 3];
    p.model_pose = vec![QsTransform::default(); 3];
    p.flags = vec![0; 3];
    p.model_calc = vec![None; 3];
    p
}

#[test]
fn access_bone_local() {
    let mut p = base_pose();
    p.model_pose[1] = id_qs(Vec4::new(1.0, 0.0, 0.0, 0.0));
    p.model_pose[2] = id_qs(Vec4::new(1.0, 3.0, 0.0, 0.0));
    p.flags[2] = FLAG_LOCAL_DIRTY;
    let preset = id_qs(Vec4::new(9.0, 9.0, 9.0, 0.0));
    p.local_pose[0] = preset;
    let returned = p.access_bone_local_space(0);
    assert_eq!(returned, preset);
    assert_eq!(p.flags, vec![2, 2, 2]);
    assert_eq!(p.local_pose[2].translation, Vec4::new(0.0, 3.0, 0.0, 0.0));
    assert_eq!(p.local_pose[2].scale, Vec4::new(1.0, 1.0, 1.0, 0.0));
    assert!(!p.model_in_sync);
}

#[test]
fn sync_local_in_sync() {
    let mut p = base_pose();
    p.local_in_sync = true;
    p.flags[1] = FLAG_LOCAL_DIRTY;
    let before = p.local_pose.clone();
    p.sync_local_space();
    assert_eq!(p.local_pose, before);
    assert_eq!(p.flags[1], FLAG_LOCAL_DIRTY);
}

#[test]
fn sync_local_dirty() {
    let mut p = base_pose();
    p.model_pose[0] = id_qs(Vec4::new(2.0, 0.0, 0.0, 0.0));
    p.model_pose[1] = id_qs(Vec4::new(2.0, 1.0, 0.0, 0.0));
    p.flags[1] = FLAG_LOCAL_DIRTY;
    p.sync_local_space();
    assert_eq!(p.local_pose[1].translation, Vec4::new(0.0, 1.0, 0.0, 0.0));
    assert_eq!(p.local_pose[1].scale, Vec4::new(1.0, 1.0, 1.0, 0.0));
    assert_eq!(p.flags[1], 0);
    assert!(p.local_in_sync);
}

#[test]
fn enforce_constraints() {
    let mut p = base_pose();
    p.lock_translation = vec![true, false, true];
    p.reference_translation[0] = Vec4::new(5.0, 0.0, 0.0, 0.0);
    p.reference_translation[2] = Vec4::new(0.0, 2.0, 0.0, 0.0);
    p.model_pose[1] = id_qs(Vec4::new(10.0, 0.0, 0.0, 0.0));
    p.enforce_constraints_model_space();
    assert_eq!(p.model_pose[0].translation, Vec4::new(5.0, 0.0, 0.0, 0.0));
    assert_eq!(p.model_pose[2].translation, Vec4::new(10.0, 2.0, 0.0, 0.0));
    assert_eq!(p.flags, vec![1, 1, 1]);
    assert_eq!(p.sync_model_calls, 1);
}
