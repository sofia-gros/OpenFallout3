// Fallout 3 / Gamebryo 2.6 準拠 GPU ハードウェアスキニング WGSL シェーダー
// 参照元: `knowledge/actor_and_skin_mesh.md`, Gamebryo 2.6 `NiSkinPartition`

struct CameraUniform {
    view_proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
};

struct PointLight {
    pos_radius: vec4<f32>,
    color_falloff: vec4<f32>,
};

struct LightingUniform {
    ambient_color: vec4<f32>,
    dir_light_color: vec4<f32>,
    dir_light_dir: vec4<f32>,
    fog_color_near: vec4<f32>,
    fog_far_power: vec4<f32>,
    point_lights: array<PointLight, 32>,
};

struct ModelUniform {
    world: mat4x4<f32>,
    specular_color: vec4<f32>,
    emissive_color: vec4<f32>,
    tint_color: vec4<f32>,
    alpha_test: u32,
    alpha_test_func: u32,
    alpha_threshold: f32,
    has_glow_map: u32,
    fade_alpha: f32,
    _pad0: f32,
    _pad1: f32,
    _pad2: f32,
};

// パーティション内のボーン変換行列パレット（最大 80 ボーン）
struct BonePalette {
    matrices: array<mat4x4<f32>, 80>,
};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;

@group(0) @binding(1)
var<uniform> lighting: LightingUniform;

@group(1) @binding(0)
var<uniform> model: ModelUniform;

@group(2) @binding(0)
var t_diffuse: texture_2d<f32>;
@group(2) @binding(1)
var s_diffuse: sampler;
@group(2) @binding(2)
var t_normal: texture_2d<f32>;
@group(2) @binding(3)
var t_glow: texture_2d<f32>;

@group(3) @binding(0)
var<uniform> bones: BonePalette;

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) tangent: vec3<f32>,
    @location(5) bitangent: vec3<f32>,
    @location(6) bone_indices: vec4<u32>,
    @location(7) bone_weights: vec4<f32>,
};

// Phase 10c: シャドウマップ (指向性光)。
// FINISHER: バインドグループ上限 (4) 適合のため group 0 の binding 2-4 に畳み込み
// (旧 group 4 を廃止し、スキニングは [camera, model, texture, bone] の 4 グループ化)。
struct LightCamera {
    light_view_proj: mat4x4<f32>,
};

@group(0) @binding(2)
var t_shadow: texture_depth_2d;
@group(0) @binding(3)
var s_shadow: sampler_comparison;
@group(0) @binding(4)
var<uniform> light_cam: LightCamera;

fn shadow_factor(world_pos: vec3<f32>) -> f32 {
    let proj = light_cam.light_view_proj * vec4<f32>(world_pos, 1.0);
    if (proj.w <= 0.0) {
        return 1.0;
    }
    let ndc = proj.xyz / proj.w;
    if (ndc.x < -1.0 || ndc.x > 1.0 || ndc.y < -1.0 || ndc.y > 1.0 || ndc.z < 0.0 || ndc.z > 1.0) {
        return 1.0;
    }
    let uv = vec2<f32>(ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5);
    let texel = 1.0 / 2048.0;
    var sum = 0.0;
    for (var x = -1; x <= 1; x = x + 1) {
        for (var y = -1; y <= 1; y = y + 1) {
            sum = sum + textureSampleCompareLevel(
                t_shadow, s_shadow,
                uv + vec2<f32>(f32(x), f32(y)) * texel,
                ndc.z - 0.0008,
            );
        }
    }
    return sum / 9.0;
}

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_normal: vec3<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) world_pos: vec3<f32>,
    @location(4) world_tangent: vec3<f32>,
    @location(5) world_bitangent: vec3<f32>,
};

@vertex
fn vs_main(in: VertexInput) -> VertexOutput {
    var out: VertexOutput;

    // Gamebryo 2.6 ハードウェアスキニング: 最大 4 ボーンの線形重み付けブレンド
    let skin_mat = in.bone_weights.x * bones.matrices[in.bone_indices.x]
                 + in.bone_weights.y * bones.matrices[in.bone_indices.y]
                 + in.bone_weights.z * bones.matrices[in.bone_indices.z]
                 + in.bone_weights.w * bones.matrices[in.bone_indices.w];

    let skinned_pos = skin_mat * vec4<f32>(in.position, 1.0);
    let world_pos = model.world * skinned_pos;
    out.world_pos = world_pos.xyz;
    out.clip_position = camera.view_proj * world_pos;

    // 法線・接線ベクトルのスキニング変換
    let skinned_normal = (skin_mat * vec4<f32>(in.normal, 0.0)).xyz;
    let skinned_tangent = (skin_mat * vec4<f32>(in.tangent, 0.0)).xyz;
    let skinned_bitangent = (skin_mat * vec4<f32>(in.bitangent, 0.0)).xyz;

    out.world_normal = normalize((model.world * vec4<f32>(skinned_normal, 0.0)).xyz);
    out.world_tangent = (model.world * vec4<f32>(skinned_tangent, 0.0)).xyz;
    out.world_bitangent = (model.world * vec4<f32>(skinned_bitangent, 0.0)).xyz;

    out.uv = in.uv;
    out.color = in.color;

    return out;
}

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_color = textureSample(t_diffuse, s_diffuse, in.uv);
    let base_color = tex_color * in.color * model.tint_color;

    // NiAlphaProperty アルファテスト (Gamebryo 2.6 仕様: 髪カットアウト等)
    if (model.alpha_test != 0u) {
        let alpha = base_color.a;
        let thresh = model.alpha_threshold;
        var test_passed: bool = true;
        switch (model.alpha_test_func) {
            case 0u: { test_passed = true; } // TEST_ALWAYS
            case 1u: { test_passed = alpha < thresh; } // TEST_LESS
            case 2u: { test_passed = abs(alpha - thresh) < 0.0039; } // TEST_EQUAL
            case 3u: { test_passed = alpha <= thresh; } // TEST_LESS_EQUAL
            case 4u: { test_passed = alpha > thresh; } // TEST_GREATER
            case 5u: { test_passed = abs(alpha - thresh) >= 0.0039; } // TEST_NOT_EQUAL
            case 6u: { test_passed = alpha >= thresh; } // TEST_GREATER_EQUAL
            case 7u: { test_passed = false; } // TEST_NEVER
            default: { test_passed = true; }
        }
        if (!test_passed) {
            discard;
        }
    }

    // 法線マップ (接空間 -> ワールド空間; 接線無しメッシュの NaN 防止ガード付き)
    let n_sample = textureSample(t_normal, s_diffuse, in.uv);
    var N = normalize(in.world_normal);
    let t_len = length(in.world_tangent);
    let b_len = length(in.world_bitangent);
    if (t_len > 0.01 && b_len > 0.01) {
        let t_norm = in.world_tangent / t_len;
        let b_norm = in.world_bitangent / b_len;
        // 11節 B1 是正: shader.wgsl と法線マップ Y 軸符号を統一 (Y 反転を廃止)。
        let n_local = normalize(n_sample.xyz * 2.0 - 1.0);
        N = normalize(t_norm * n_local.x + b_norm * n_local.y + N * n_local.z);
    }

    let gloss = n_sample.a;
    let V = normalize(camera.camera_pos.xyz - in.world_pos);
    // shader.wgsl と統一: NiMaterialProperty の glossiness を使用 (K6 是正)
    let spec_power = max(model.specular_color.w, 1.0);
    let is_skin = model.has_glow_map == 2u;
    let n_dot_v = clamp(dot(N, V), 0.0, 1.0);
    let skin_rim_base = (1.0 - n_dot_v) * (1.0 - n_dot_v) * 0.5;

    // ディレクショナルライト (太陽光 / 主光源; shader.wgsl と符号・ゼロ長ガードを統一)
    var diff = vec3<f32>(0.0);
    var spec = vec3<f32>(0.0);
    let dir_len = length(lighting.dir_light_dir.xyz);
    if (dir_len > 0.001) {
        let L = lighting.dir_light_dir.xyz / dir_len;
        let raw_ndotl = dot(N, L);
        let NdotL = max(raw_ndotl, 0.0);
        let shadow = shadow_factor(in.world_pos);
        diff = lighting.dir_light_color.rgb * NdotL * shadow;
        if (is_skin) {
            // 原典 shaderpackage017.sdp SKIN2000.pso 準拠
            let v_dot_neg_l = clamp(dot(V, -L), 0.0, 1.0);
            diff += lighting.dir_light_color.rgb * (v_dot_neg_l * skin_rim_base * shadow);
        }
        if (NdotL > 0.0 && gloss > 0.01) {
            let H = normalize(L + V);
            let NdotH = max(dot(N, H), 0.0);
            let spec_intensity = pow(NdotH, spec_power) * gloss;
            spec = lighting.dir_light_color.rgb * model.specular_color.rgb * spec_intensity * shadow;
        }
    }

    // 点光源の累積
    var point_diffuse = vec3<f32>(0.0);
    var point_specular = vec3<f32>(0.0);
    let num_lights = min(u32(lighting.fog_far_power.z), 32u);

    for (var i = 0u; i < num_lights; i = i + 1u) {
        let p_pos = lighting.point_lights[i].pos_radius.xyz;
        let radius = lighting.point_lights[i].pos_radius.w;
        if (radius <= 0.001) {
            continue;
        }
        let p_color = lighting.point_lights[i].color_falloff.rgb;

        let to_light = p_pos - in.world_pos;
        let dist = length(to_light);
        if (dist >= radius) {
            continue;
        }

        let p_dir = to_light / dist;
        // 11節 B1 是正: shader.wgsl と点光源減衰式を統一 (LIGH falloff 指数を使用)。
        let falloff = max(lighting.point_lights[i].color_falloff.w, 0.0);
        let norm_dist = clamp(dist / radius, 0.0, 1.0);
        let smooth_atten = pow(1.0 - norm_dist, falloff);

        let raw_p = dot(N, p_dir);
        let p_ndotl = max(raw_p, 0.0);
        point_diffuse += p_color * p_ndotl * smooth_atten;
        if (is_skin) {
            // 原典 shaderpackage017.sdp SKIN2000.pso 準拠
            let v_dot_neg_l = clamp(dot(V, -p_dir), 0.0, 1.0);
            point_diffuse += p_color * (smooth_atten * v_dot_neg_l * skin_rim_base);
        }

        if (p_ndotl > 0.0 && gloss > 0.01) {
            let p_h = normalize(p_dir + V);
            let p_ndoth = max(dot(N, p_h), 0.0);
            let p_spec_int = pow(p_ndoth, spec_power) * gloss;
            point_specular += p_color * model.specular_color.rgb * p_spec_int * smooth_atten;
        }
    }

    // 自己発光 (has_glow_map == 1u のみグローマップを適用; 11節 B11 是正)
    var emissive_light = model.emissive_color.rgb * model.emissive_color.w;
    if (model.has_glow_map == 1u) {
        let glow_sample = textureSample(t_glow, s_diffuse, in.uv);
        let emissive_base = select(emissive_light, vec3<f32>(model.emissive_color.w), dot(emissive_light, emissive_light) < 1e-6);
        emissive_light = glow_sample.rgb * emissive_base;
    }

    // 環境光 + ディフューズ + スペキュラ + エミッシブ合成 (07節 U4 是正: 3u = NoLighting 無照明)
    let ambient = lighting.ambient_color.rgb;
    let total_light = ambient + diff + point_diffuse;
    var final_color = select(
        base_color.rgb * total_light + spec + point_specular + emissive_light,
        base_color.rgb + emissive_light,
        model.has_glow_map == 3u,
    );

    // 距離フォグ (Fallout 3 指数フォグ)
    let fog_near = lighting.fog_color_near.w;
    let fog_far = lighting.fog_far_power.x;
    let fog_power = lighting.fog_far_power.y;
    let cam_dist = length(camera.camera_pos.xyz - in.world_pos);

    if (cam_dist > fog_near && fog_far > fog_near) {
        let fog_factor = clamp((cam_dist - fog_near) / (fog_far - fog_near), 0.0, 1.0);
        let fog_amount = pow(fog_factor, fog_power);
        final_color = mix(final_color, lighting.fog_color_near.rgb, fog_amount);
    }

    return vec4<f32>(final_color, base_color.a * model.fade_alpha);
}
