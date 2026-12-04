// Phase 10c: 指向性光シャドウマップ深度専用シェーダー。
// 参照元: Gamebryo 2.6 / D3D9 のシャドウマップパス (光源視点の深度のみを記録する)。

struct LightCamera {
    view_proj: mat4x4<f32>,
};

struct ModelUniform {
    world: mat4x4<f32>,
};

@group(0) @binding(0)
var<uniform> light: LightCamera;

@group(1) @binding(0)
var<uniform> model: ModelUniform;

@vertex
fn vs_main(@location(0) position: vec3<f32>) -> @builtin(position) vec4<f32> {
    return light.view_proj * model.world * vec4<f32>(position, 1.0);
}
