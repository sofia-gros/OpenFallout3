// ---- 0x005b3d10: effect update with shared-reference release --------------
// Trace: base update result kept; if the shared reference is present with
// refcount 1 it is reset; then (re-reading the reference) if an output and
// the reference are present, the world transform of the local transform is
// written out with scale = |scale| computed through double.
#[derive(Clone, Copy, Default)]
pub struct Transform {
    pub position: [f32; 3],
    pub rotation: [f32; 4],
    pub scale: f32,
}

pub trait SharedRefSeams {
    fn base_update(&mut self, time: f32) -> bool;
    fn world_transform(&mut self, local: &Transform) -> Transform;
}

pub struct SharedRef {
    pub present: bool,
    pub refs: u32,
}

pub struct EffectOut {
    pub output: Option<Transform>,
    pub local: Transform,
}

// 0x005b3d10
pub fn effect_update<S: SharedRefSeams>(
    reference: &mut SharedRef,
    fx: &mut EffectOut,
    time: f32,
    seams: &mut S,
) -> bool {
    let result = seams.base_update(time);
    if reference.present && reference.refs == 1 {
        reference.present = false; // Reset()
    }
    if fx.output.is_some() && reference.present {
        let value = seams.world_transform(&fx.local);
        let scale = (value.scale as f64).abs() as f32;
        let out = fx.output.as_mut().unwrap();
        out.position = value.position;
        out.rotation = value.rotation;
        out.scale = scale;
    }
    result
}

