//! 0x006fe160 (apply a physics impulse from an actor to another).

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Point {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Point {
    fn sub(self, o: Point) -> Point {
        Point { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z }
    }
    fn mul(self, s: f32) -> Point {
        Point { x: self.x * s, y: self.y * s, z: self.z * s }
    }
    fn unitize(mut self) -> Point {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
        if len != 0.0 {
            self.x /= len;
            self.y /= len;
            self.z /= len;
        }
        self
    }
}

pub trait ImpulseSeam {
    fn get_scene(&mut self) -> Option<u32>;
    fn is_ghost(&mut self) -> bool;
    fn manager(&mut self, scene: u32) -> Option<u32>;
    fn source_node(&mut self, source: u32) -> Option<u32>;
    fn node_transform_point(&mut self, node: u32, p: Point) -> Point;
    /// (hi1, lo1, hi2, lo2) global impulse parameters.
    fn params(&mut self) -> (f32, f32, f32, f32);
    fn is_player(&mut self) -> bool;
    fn flag5a8(&mut self) -> bool;
    fn unk_8c(&mut self) -> bool;
    fn owner_special(&mut self) -> Option<bool>;
    fn call_9154b0(&mut self, manager: u32, v: f32, special: bool);
    fn debug_counter(&mut self) -> i32;
    fn source_is_special(&mut self, source: u32) -> bool;
    fn make_effect(&mut self, impulse: Point, color: (f32, f32, f32, f32)) -> u32;
    fn effect_set_position(&mut self, effect: u32, pos: Point);
    fn scene_add_effect(&mut self, effect: u32);
    fn scale_const(&mut self) -> f32;
    fn query_w(&mut self) -> f32;
    fn query_hit_part(&mut self, scene: u32, pos: Point) -> Option<u32>;
    fn fallback_part(&mut self, scene: u32) -> Option<u32>;
    fn part_name(&mut self, part: u32) -> String;
    fn log_hit(&mut self, name: &str);
    fn apply(&mut self, manager: u32, impulse: Point, part: Option<u32>, second: bool);
    fn second_part(&mut self, scene: u32) -> Option<u32>;
}

/// 0x006fe160
pub fn apply_impulse(
    self_id: u32,
    source: u32,
    mut strength: f32,
    secondary: f32,
    start: Point,
    end: Point,
    fx: &mut dyn ImpulseSeam,
) {
    let _ = self_id;
    let scene = fx.get_scene();
    if fx.is_ghost() {
        return;
    }
    let scene = scene.unwrap_or(0);
    let manager = fx.manager(scene);
    let mut origin = Point::default();
    let mut target = Point::default();
    if let Some(node) = fx.source_node(source) {
        origin = fx.node_transform_point(node, start);
        target = fx.node_transform_point(node, end);
    }
    let mut direction = target.sub(origin).unitize();
    let mut part: Option<u32> = None;
    if let Some(manager) = manager {
        if strength > 100.0 {
            strength = 100.0f32;
        }
        let (hi1, lo1, hi2, lo2) = fx.params();
        let difference = hi1 - lo1;
        let mut primary = difference * strength * 0.009999999776482582 + lo1;
        let difference2 = hi2 - lo2;
        let amount = difference2 * secondary + lo2;
        if secondary > 75.0f32 {
            primary = 0.0;
        }
        if primary != 0.0 || amount != 0.0 {
            let mut enabled = true;
            if fx.is_player() {
                enabled = fx.flag5a8();
            }
            if !fx.unk_8c() && enabled {
                let mut special = false;
                if let Some(s) = fx.owner_special() {
                    special = s;
                }
                fx.call_9154b0(manager, 0.0, special);
            }
            if primary != 0.0 {
                let impulse = direction.mul(primary);
                if fx.debug_counter() > 0 {
                    let color = if fx.source_is_special(source) {
                        (0.0, 0.0, 1.0, 1.0)
                    } else {
                        (1.0, 0.0, 0.0, 1.0)
                    };
                    let effect = fx.make_effect(impulse.mul(0.1), color);
                    fx.effect_set_position(effect, target);
                    fx.scene_add_effect(effect);
                }
                if enabled {
                    let scale = fx.scale_const();
                    let scaled = Point { x: target.x * scale, y: target.y * scale, z: target.z * scale };
                    let _w = fx.query_w();
                    if let Some(p) = fx.query_hit_part(scene, scaled) {
                        part = Some(p);
                    }
                    if part.is_none() {
                        part = fx.fallback_part(scene);
                    }
                    if let Some(p) = part {
                        let name = fx.part_name(p);
                        fx.log_hit(&name);
                    }
                    fx.apply(manager, impulse, part, false);
                }
            }
            if amount != 0.0 && enabled {
                direction.x += 1.0;
                direction.y += 1.0;
                let direction = direction.unitize();
                let impulse = direction.mul(primary);
                let part2 = fx.second_part(scene);
                fx.apply(manager, impulse, part2, true);
            }
        }
    }
}

/// Recording seam used by the trace tests.
#[derive(Default)]
pub struct ImpulseFx {
    pub ghost: bool,
    pub manager: Option<u32>,
    pub params: (f32, f32, f32, f32),
    pub log: Vec<String>,
}

impl ImpulseSeam for ImpulseFx {
    fn get_scene(&mut self) -> Option<u32> { Some(1) }
    fn is_ghost(&mut self) -> bool { self.ghost }
    fn manager(&mut self, _scene: u32) -> Option<u32> { self.manager }
    fn source_node(&mut self, _source: u32) -> Option<u32> { Some(9) }
    fn node_transform_point(&mut self, _node: u32, p: Point) -> Point { p }
    fn params(&mut self) -> (f32, f32, f32, f32) { self.params }
    fn is_player(&mut self) -> bool { false }
    fn flag5a8(&mut self) -> bool { true }
    fn unk_8c(&mut self) -> bool { true }
    fn owner_special(&mut self) -> Option<bool> { None }
    fn call_9154b0(&mut self, _manager: u32, _v: f32, _special: bool) {}
    fn debug_counter(&mut self) -> i32 { 0 }
    fn source_is_special(&mut self, _source: u32) -> bool { false }
    fn make_effect(&mut self, _impulse: Point, _color: (f32, f32, f32, f32)) -> u32 { 0 }
    fn effect_set_position(&mut self, _effect: u32, _pos: Point) {}
    fn scene_add_effect(&mut self, _effect: u32) {}
    fn scale_const(&mut self) -> f32 { 1.0 }
    fn query_w(&mut self) -> f32 { 0.0 }
    fn query_hit_part(&mut self, _scene: u32, _pos: Point) -> Option<u32> { None }
    fn fallback_part(&mut self, _scene: u32) -> Option<u32> { None }
    fn part_name(&mut self, _part: u32) -> String { String::new() }
    fn log_hit(&mut self, _name: &str) {}
    fn apply(&mut self, _manager: u32, impulse: Point, _part: Option<u32>, second: bool) {
        if second {
            self.log.push(format!("apply2:{},{},{}", impulse.x as i32, impulse.y as i32, impulse.z as i32));
        } else {
            self.log.push(format!("apply:{}", impulse.x));
        }
    }
    fn second_part(&mut self, _scene: u32) -> Option<u32> { None }
}
