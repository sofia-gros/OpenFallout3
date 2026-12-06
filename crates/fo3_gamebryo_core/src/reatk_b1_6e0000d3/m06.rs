//! 0x006e75e0 (Pipboy / menu frame render).

pub trait FrameSeam {
    fn get_camera(&mut self) -> Option<u32>;
    fn tes_camera(&mut self) -> Option<u32>;
    fn member_camera(&mut self) -> Option<u32>;
    fn clear_buffer(&mut self, renderer: u32, a: i32, b: i32);
    fn get_world_root(&mut self) -> u32;
    fn set_cull_mode(&mut self, mode: i32);
    fn get_always_draw(&mut self, root: u32) -> bool;
    fn set_always_draw(&mut self, root: u32, on: bool);
    fn player_774b50(&mut self) -> bool;
    fn player_721eb0(&mut self) -> bool;
    fn get_local_translate(&mut self, node: u32) -> [f32; 3];
    fn set_local_translate(&mut self, node: u32, v: [f32; 3]);
    fn get_world_translate(&mut self, node: u32) -> [f32; 3];
    fn update_node(&mut self, node: u32);
    fn camera_parent(&mut self, cam: u32) -> Option<u32>;
    fn shadow_set_camera_pos_neg(&mut self, root: u32);
    fn shadow_set_camera_pos_const(&mut self);
    fn player_position(&mut self) -> [f32; 3];
    fn menu_world_translate(&mut self) -> [f32; 3];
    fn menu_input_active(&mut self) -> bool;
    fn update_menu_input(&mut self);
    fn camera_port(&mut self, cam: u32) -> [f32; 4];
    fn set_camera_port(&mut self, cam: u32, port: [f32; 4]);
    fn screen_square(&mut self) -> bool;
    fn set_camera_port_global(&mut self, cam: u32);
    fn call_b0dfd0(&mut self, a: i32, b: bool);
    fn culler_set_camera(&mut self, cam: u32);
    fn culler_set_accumulator(&mut self, acc: Option<u32>);
    fn acc_set_shadow_scene(&mut self, acc: u32);
    fn call_aef280(&mut self, cam: u32, node: u32);
    fn call_aef470(&mut self, cam: u32, acc: u32, v: i32);
    fn acc_00ae7400(&mut self, acc: u32, v: i32);
    fn dec_175aa0(&mut self);
    fn dec_175a64(&mut self);
    fn dec_175a60(&mut self);
    fn menu_alpha(&mut self) -> Option<u32>;
    fn alpha_set_blending(&mut self, alpha: u32, on: bool);
    fn alpha_set_src(&mut self, alpha: u32, v: i32);
    fn alpha_set_dest(&mut self, alpha: u32, v: i32);
    fn menu_root_update(&mut self);
    fn call_699c10(&mut self, v: u32);
    fn menu_value_47b7b0(&mut self) -> u32;
    fn call_b0da80(&mut self, a: i32, b: i32);
    fn call_b0da30(&mut self, a: bool, b: i32);
    fn node_0f4(&mut self) -> u32;
    fn node_0f8(&mut self) -> u32;
    fn node_0fc(&mut self) -> u32;
    fn menu_root(&mut self) -> u32;
    fn acc_088(&mut self) -> u32;
    fn acc_098(&mut self) -> u32;
}

/// 0x006e75e0
pub fn render_pipboy_frame(geom: u32, renderer: u32, fx: &mut dyn FrameSeam) {
    let _ = geom;
    let culler_acc_088 = fx.acc_088();
    let culler_acc_098 = fx.acc_098();
    let mut camera = fx.get_camera();
    fx.clear_buffer(renderer, 0, 4);
    let root = fx.get_world_root();
    fx.set_cull_mode(1);
    let always_draw = fx.get_always_draw(root);
    let first_person_camera = camera.or_else(|| fx.tes_camera());
    let mut saved_parent_translate: Option<[f32; 3]> = None;
    if fx.player_774b50() {
        let cam_transform = fx.get_local_translate(root);
        let player_pos = fx.player_position();
        fx.set_local_translate(root, player_pos);
        fx.update_node(root);
        fx.set_local_translate(root, cam_transform);
        if let Some(fp) = first_person_camera {
            if let Some(parent) = fx.camera_parent(fp) {
                saved_parent_translate = Some(fx.get_local_translate(parent));
                let wt = fx.menu_world_translate();
                fx.set_local_translate(parent, wt);
                fx.update_node(parent);
            }
        }
        fx.shadow_set_camera_pos_neg(root);
    }
    if fx.menu_input_active() {
        fx.update_menu_input();
    }
    if camera.is_none() {
        camera = fx.tes_camera();
        if camera.is_none() {
            camera = fx.member_camera();
        }
    }
    let camera = camera.unwrap_or(0);
    let view_port = fx.camera_port(camera);
    if fx.screen_square() {
        fx.set_camera_port_global(camera);
    }
    fx.call_b0dfd0(0, true);
    fx.culler_set_camera(camera);
    fx.culler_set_accumulator(Some(culler_acc_088));
    fx.acc_set_shadow_scene(culler_acc_088);
    fx.call_aef280(camera, root);
    fx.call_aef470(camera, culler_acc_088, 0);
    fx.acc_00ae7400(culler_acc_088, 6);
    fx.culler_set_accumulator(None);
    fx.dec_175aa0();
    fx.call_b0dfd0(7, false);
    let alpha = fx.menu_alpha();
    if let Some(a) = alpha {
        fx.alpha_set_blending(a, true);
        fx.alpha_set_src(a, 6);
        fx.alpha_set_dest(a, 0);
        fx.menu_root_update();
    }
    let menu_value = fx.menu_value_47b7b0();
    fx.call_699c10(menu_value);
    fx.culler_set_camera(camera);
    fx.culler_set_accumulator(Some(culler_acc_098));
    fx.call_b0da80(0, 1);
    if fx.player_721eb0() && fx.menu_input_active() {
        let n = fx.node_0f4();
        fx.call_aef280(camera, n);
        let n = fx.node_0f8();
        fx.call_aef280(camera, n);
        let n = fx.node_0fc();
        fx.call_aef280(camera, n);
        fx.call_b0da30(false, 1);
    }
    let menu_root = fx.menu_root();
    fx.call_aef280(camera, menu_root);
    fx.call_aef470(camera, culler_acc_098, 0);
    fx.dec_175a64();
    fx.call_b0da80(1, 0);
    if fx.player_721eb0() && fx.menu_input_active() {
        fx.dec_175a60();
        fx.call_b0da30(true, 0);
    }
    fx.culler_set_accumulator(None);
    fx.call_699c10(0);
    if let Some(a) = alpha {
        fx.alpha_set_blending(a, false);
    }
    fx.set_camera_port(camera, view_port);
    if fx.player_774b50() {
        fx.update_node(root);
        fx.set_always_draw(root, always_draw);
        if let Some(fp) = first_person_camera {
            if let Some(parent) = fx.camera_parent(fp) {
                if let Some(saved) = saved_parent_translate {
                    fx.set_local_translate(parent, saved);
                }
                fx.update_node(parent);
            }
        }
        fx.shadow_set_camera_pos_const();
    }
    fx.set_cull_mode(0);
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct FrameFx {
    pub camera: Option<u32>,
    pub alpha: Option<u32>,
    pub log: Vec<String>,
}

impl FrameSeam for FrameFx {
    fn get_camera(&mut self) -> Option<u32> { self.camera }
    fn tes_camera(&mut self) -> Option<u32> { None }
    fn member_camera(&mut self) -> Option<u32> { None }
    fn clear_buffer(&mut self, _renderer: u32, a: i32, b: i32) { self.log.push(format!("clearbuf:{a}:{b}")); }
    fn get_world_root(&mut self) -> u32 { 1 }
    fn set_cull_mode(&mut self, mode: i32) { self.log.push(format!("cullmode:{mode}")); }
    fn get_always_draw(&mut self, _root: u32) -> bool { false }
    fn set_always_draw(&mut self, _root: u32, _on: bool) {}
    fn player_774b50(&mut self) -> bool { false }
    fn player_721eb0(&mut self) -> bool { false }
    fn get_local_translate(&mut self, _node: u32) -> [f32; 3] { [0.0; 3] }
    fn set_local_translate(&mut self, _node: u32, _v: [f32; 3]) {}
    fn get_world_translate(&mut self, _node: u32) -> [f32; 3] { [0.0; 3] }
    fn update_node(&mut self, _node: u32) {}
    fn camera_parent(&mut self, _cam: u32) -> Option<u32> { None }
    fn shadow_set_camera_pos_neg(&mut self, _root: u32) {}
    fn shadow_set_camera_pos_const(&mut self) {}
    fn player_position(&mut self) -> [f32; 3] { [0.0; 3] }
    fn menu_world_translate(&mut self) -> [f32; 3] { [0.0; 3] }
    fn menu_input_active(&mut self) -> bool { false }
    fn update_menu_input(&mut self) {}
    fn camera_port(&mut self, _cam: u32) -> [f32; 4] { [0.0; 4] }
    fn set_camera_port(&mut self, _cam: u32, _port: [f32; 4]) {}
    fn screen_square(&mut self) -> bool { false }
    fn set_camera_port_global(&mut self, _cam: u32) {}
    fn call_b0dfd0(&mut self, a: i32, b: bool) { self.log.push(format!("b0dfd0:{a}:{b}")); }
    fn culler_set_camera(&mut self, _cam: u32) {}
    fn culler_set_accumulator(&mut self, _acc: Option<u32>) {}
    fn acc_set_shadow_scene(&mut self, _acc: u32) {}
    fn call_aef280(&mut self, _cam: u32, _node: u32) {}
    fn call_aef470(&mut self, _cam: u32, _acc: u32, _v: i32) {}
    fn acc_00ae7400(&mut self, _acc: u32, _v: i32) {}
    fn dec_175aa0(&mut self) { self.log.push("dec175aa0".into()); }
    fn dec_175a64(&mut self) { self.log.push("dec175a64".into()); }
    fn dec_175a60(&mut self) { self.log.push("dec175a60".into()); }
    fn menu_alpha(&mut self) -> Option<u32> { self.alpha }
    fn alpha_set_blending(&mut self, _alpha: u32, on: bool) { self.log.push(format!("alphablend:{on}")); }
    fn alpha_set_src(&mut self, _alpha: u32, _v: i32) {}
    fn alpha_set_dest(&mut self, _alpha: u32, _v: i32) {}
    fn menu_root_update(&mut self) {}
    fn call_699c10(&mut self, _v: u32) {}
    fn menu_value_47b7b0(&mut self) -> u32 { 0 }
    fn call_b0da80(&mut self, _a: i32, _b: i32) {}
    fn call_b0da30(&mut self, _a: bool, _b: i32) {}
    fn node_0f4(&mut self) -> u32 { 0 }
    fn node_0f8(&mut self) -> u32 { 0 }
    fn node_0fc(&mut self) -> u32 { 0 }
    fn menu_root(&mut self) -> u32 { 0 }
    fn acc_088(&mut self) -> u32 { 88 }
    fn acc_098(&mut self) -> u32 { 98 }
}
