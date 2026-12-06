// Pose functions: 0x00955d90, 0x00955370, 0x00956290.
use crate::common::QsTransform;

pub const FLAG_LOCAL_DIRTY: u32 = 0x1;
pub const FLAG_MODEL_DIRTY: u32 = 0x2;
pub const FLAG_INTERNAL1: u32 = 0x4;

#[derive(Clone, Debug, Default)]
pub struct Pose {
    pub parents: Vec<i16>,
    pub lock_translation: Vec<bool>,
    pub reference_translation: Vec<crate::common::Vec4>,
    pub local_pose: Vec<QsTransform>,
    pub model_pose: Vec<QsTransform>,
    pub flags: Vec<u32>,
    pub model_in_sync: bool,
    pub local_in_sync: bool,
    pub sync_model_calls: u32,
    // seam: model-space calculation for a dirty bone (canon helper not in scope)
    pub model_calc: Vec<Option<QsTransform>>,
}

impl Pose {
    fn set_flag(&mut self, i: usize, f: u32) {
        self.flags[i] |= f;
    }
    fn clear_flag(&mut self, i: usize, f: u32) {
        self.flags[i] &= !f;
    }
    fn flag_on(&self, i: usize, f: u32) -> bool {
        self.flags[i] & f != 0
    }

    fn get_bone_model_space(&mut self, i: usize) -> QsTransform {
        if !self.flag_on(i, FLAG_MODEL_DIRTY) {
            self.model_pose[i]
        } else if let Some(v) = self.model_calc[i] {
            v
        } else {
            self.model_pose[i]
        }
    }

    fn get_bone_local_space(&mut self, i: usize) -> QsTransform {
        if !self.flag_on(i, FLAG_LOCAL_DIRTY) {
            return self.local_pose[i];
        }
        let model_from_bone = self.model_pose[i];
        let parent = self.parents[i];
        if parent != -1 {
            let model_from_parent = self.get_bone_model_space(parent as usize);
            self.local_pose[i] = QsTransform::mul_inverse_mul(&model_from_parent, &model_from_bone);
        } else {
            self.local_pose[i] = model_from_bone;
        }
        self.clear_flag(i, FLAG_LOCAL_DIRTY);
        self.local_pose[i]
    }

    fn make_all_children_local_space(&mut self, bone: usize) {
        let num = self.parents.len();
        self.set_flag(bone, FLAG_INTERNAL1);
        for i in (bone + 1)..num {
            let parent = self.parents[i];
            if parent >= 0 && self.flag_on(parent as usize, FLAG_INTERNAL1) {
                self.get_bone_local_space(i);
                self.set_flag(i, FLAG_INTERNAL1);
                self.model_in_sync = false;
            }
        }
        for i in (bone + 1)..num {
            let mut f = self.flags[i];
            if f & FLAG_INTERNAL1 != 0 {
                f |= FLAG_MODEL_DIRTY;
                f &= !FLAG_INTERNAL1;
                self.flags[i] = f;
            }
        }
    }

    // 0x00956290: access bone local space
    pub fn access_bone_local_space(&mut self, bone: usize) -> QsTransform {
        self.make_all_children_local_space(bone);
        self.get_bone_local_space(bone);
        self.flags[bone] = FLAG_MODEL_DIRTY;
        self.model_in_sync = false;
        self.local_pose[bone]
    }

    // 0x00955370: sync local space
    pub fn sync_local_space(&mut self) {
        if self.local_in_sync {
            return;
        }
        let num = self.parents.len();
        for b in 0..num {
            if self.flag_on(b, FLAG_LOCAL_DIRTY) {
                let model = self.model_pose[b];
                let parent = self.parents[b];
                if parent != -1 {
                    let parent_model = self.model_pose[parent as usize];
                    self.local_pose[b] = QsTransform::mul_inverse_mul(&parent_model, &model);
                } else {
                    self.local_pose[b] = model;
                }
                self.clear_flag(b, FLAG_LOCAL_DIRTY);
            }
        }
        self.local_in_sync = true;
    }

    // 0x00955d90: enforce skeleton constraints in model space.
    // Seam: the model-space sync step is counted, not reimplemented here.
    pub fn enforce_constraints_model_space(&mut self) {
        self.sync_model_calls += 1;
        let num = self.parents.len();
        for bone in 0..num {
            let parent = self.parents[bone];
            if self.lock_translation[bone] {
                let local_translation = self.reference_translation[bone];
                if parent != -1 {
                    let parent_model = self.model_pose[parent as usize];
                    let rotated = local_translation.rotated_dir(&parent_model.rotation);
                    self.model_pose[bone].translation = rotated.add4(&parent_model.translation);
                } else {
                    self.model_pose[bone].translation = local_translation;
                }
                self.set_flag(bone, FLAG_LOCAL_DIRTY);
                self.set_flag(bone, FLAG_INTERNAL1);
            } else if parent != -1 && self.flag_on(parent as usize, FLAG_INTERNAL1) {
                self.set_flag(bone, FLAG_LOCAL_DIRTY);
            }
        }
        for i in 0..num {
            self.clear_flag(i, 0x4 | 0x8 | 0x10);
        }
    }
}
