//! Recursive scene counting, usable-object filtering, linear casts,
//! save-buffer writers, splash effects, wind updates, collidable
//! entries, receiver registration and the pending queue drain.

use crate::wv_b26::m06::{Point3, Vec4};

// ---- recursive scene accumulation ----

pub struct SceneNode {
    pub table: u64,
    pub fields: [i32; 39],
    pub children: Vec<Option<usize>>,
    pub capacity: u16,
    pub count: u16,
    pub has_children: bool,
}

pub struct SceneObject {
    pub table: u64,
    pub fields: [i32; 2],
    pub kind: i32,
    pub counter: u64,
    pub rest: [i32; 5],
    pub target: Option<usize>,
}

pub struct SceneOps {
    /// Resolves a scene through its wrapper chain (root, middle,
    /// chain) to the head node's object index, when every link in
    /// the chain is present.
    pub wrap: fn(usize) -> Option<Option<usize>>,
    pub counter_count: fn(u64) -> i32,
    pub object_count: fn(u64) -> i32,
}

pub fn accumulate_scene(
    scenes: &[SceneNode],
    objects: &[SceneObject],
    scene: Option<usize>,
    first: &mut i32,
    second: &mut i32,
    ops: &SceneOps,
) {
    let scene_index = match scene {
        None => return,
        Some(s) => s,
    };
    if let Some(head) = (ops.wrap)(scene_index) {
        if let Some(object_index) = head {
            let object = &objects[object_index];
            if object.kind == 0x16 {
                *second += (ops.counter_count)(object.counter);
            } else if object.kind == 7 {
                *first += (ops.object_count)(object.table);
            } else if object.kind == 0xb {
                if let Some(target) = object.target {
                    let target_object = &objects[target];
                    *second += (ops.counter_count)(target_object.counter);
                }
            }
        }
    }
    let scene_ref = &scenes[scene_index];
    if scene_ref.has_children {
        for i in 0..scene_ref.count as usize {
            accumulate_scene(scenes, objects, scene_ref.children[i], first, second, ops);
        }
    }
}

// ---- usable object: kind filter over property flags ----

pub struct PropertyFlags {
    pub fields: [u32; 7],
    pub flags: u32,
}

pub struct SceneProperties {
    pub fields: [u32; 4],
    pub properties: PropertyFlags,
    pub rest: [u32; 53],
    pub kind: u8,
}

pub struct RuntimeObject {
    pub operations: u64,
    pub field_04: u32,
    pub properties: Option<SceneProperties>,
    pub is_target_kind: bool,
}

pub fn usable_object(owner: Option<&RuntimeObject>) -> Option<u64> {
    if let Some(object) = owner {
        if object.is_target_kind {
            if let Some(properties) = &object.properties {
                let usable = properties.kind != 7;
                if usable {
                    match properties.properties.flags & 0x7f {
                        4 | 5 | 6 | 8 | 10 | 12 | 13 | 14 | 29 => {
                            return Some(object.operations);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    None
}

// ---- linear cast query ----

#[derive(Clone, Copy)]
pub struct CastInput {
    pub to: Vec4,
    pub max_extra_penetration: f32,
    pub start_point_tolerance: f32,
}

pub struct CastCollector {
    pub table: u64,
    pub early_out_distance: f32,
    pub field_08: u32,
    pub field_0c: u32,
    pub hits: Option<u64>,
    pub hit_count: i32,
    pub hit_capacity: u32,
    pub field_1c: u32,
    pub world: Option<u64>,
}

fn set_scaled(point: &Point3, scale: f64) -> Vec4 {
    Vec4 {
        x: (point.x as f64 * scale) as f32,
        y: (point.y as f64 * scale) as f32,
        z: (point.z as f64 * scale) as f32,
        w: 0.0,
    }
}

pub fn linear_cast(
    collector: &mut CastCollector,
    start: &Point3,
    direction: &Point3,
    length: f32,
    scale: f64,
    global_distance: f32,
    set_filter: &mut dyn FnMut(u32, u64),
    world_cast: &mut dyn FnMut(u64, &Vec4, &CastInput, &mut CastCollector),
    sort_hits: &mut dyn FnMut(),
) -> bool {
    let end = Point3 {
        x: start.x + direction.x * length,
        y: start.y + direction.y * length,
        z: start.z + direction.z * length,
    };
    set_filter(0x27, 0x6016777e);
    let query = collector.world;
    if let Some(world) = query {
        let from = set_scaled(start, scale);
        let mut input = CastInput {
            to: Vec4 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
                w: 0.0,
            },
            max_extra_penetration: 0.0,
            start_point_tolerance: 0.0,
        };
        input.start_point_tolerance = 0.01;
        input.max_extra_penetration = 0.01;
        input.to = set_scaled(&end, scale);
        collector.hit_count = 0;
        collector.early_out_distance = global_distance;
        world_cast(world, &from, &input, collector);
        if collector.hit_count > 0 {
            sort_hits();
            return true;
        }
    } else {
        collector.early_out_distance = global_distance;
        collector.hit_count = 0;
    }
    false
}

// ---- save: write four ids then eleven raw fields in order ----

pub struct SaveShell {
    pub fields_00: [u32; 4],
    pub m10: Option<u64>,
    pub m14: Option<u64>,
    pub m18: Option<u64>,
    pub m1c: Option<u64>,
    pub rest: [u32; 45],
    pub m_b4: i32,
    pub m_b8: i32,
    pub m_bc: i32,
    pub mid: [u32; 9],
    pub m_e4: i32,
    pub m_e8: i32,
    pub m_ec: i32,
    pub m_f0: i32,
    pub m_f4: i32,
    pub m_f8: i32,
    pub tail: [u32; 6],
    pub m110: i32,
    pub field_114: u32,
    pub m118: i32,
}

pub fn save_shell(
    shell: &SaveShell,
    write_id: &mut dyn FnMut(Option<u64>, i32),
    write_bytes: &mut dyn FnMut(i32, i32, i32),
) {
    write_id(shell.m10, 0);
    write_id(shell.m14, 0);
    write_id(shell.m18, 0);
    write_id(shell.m1c, 0);
    write_bytes(shell.m_ec, 4, 0);
    write_bytes(shell.m_f0, 4, 0);
    write_bytes(shell.m_f4, 4, 0);
    write_bytes(shell.m118, 4, 0);
    write_bytes(shell.m110, 4, 0);
    write_bytes(shell.m_b4, 4, 0);
    write_bytes(shell.m_b8, 4, 0);
    write_bytes(shell.m_bc, 4, 0);
    write_bytes(shell.m_e4, 4, 0);
    write_bytes(shell.m_e8, 4, 0);
    write_bytes(shell.m_f8, 4, 0);
}

// ---- save: versioned field writer ----

pub struct VersionedRecord {
    pub fields: [i32; 4],
    pub form_a: Option<i32>,
    pub form_b: Option<i32>,
    pub form_c: Option<i32>,
    pub form_d: Option<i32>,
    pub rest: [i32; 51],
    pub field_ec: i32,
    pub field_f0: i32,
    pub field_f4: i32,
    pub field_f8: i32,
    pub mid: [i32; 5],
    pub field_110: i32,
    pub field_114: i32,
    pub field_118: i32,
}

pub fn save_versioned(
    record: &VersionedRecord,
    buffer_version: u8,
    write_int: &mut dyn FnMut(i32, i32),
    write_raw: &mut dyn FnMut(i32, i32),
) {
    let a = record.form_a.unwrap_or(0);
    write_int(a, 4);
    let b = record.form_b.unwrap_or(0);
    write_int(b, 4);
    let c = record.form_c.unwrap_or(0);
    write_int(c, 4);
    if buffer_version >= 0x5d {
        let d = record.form_d.unwrap_or(0);
        write_int(d, 4);
    }
    write_raw(record.field_ec, 4);
    write_raw(record.field_f0, 4);
    write_raw(record.field_f4, 4);
    write_raw(record.field_f8, 4);
    if buffer_version >= 0x69 {
        write_raw(record.field_118, 4);
        write_raw(record.field_110, 4);
    }
}

// ---- splash effect on water entry ----

#[derive(Clone, Copy)]
pub struct Position {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub struct SplashOwner {
    pub fields: [i32; 7],
    pub cooldown: f32,
}

pub struct SplashOps<'a> {
    pub part_flags: &'a mut dyn FnMut(u64) -> Option<u32>,
    pub base_size: &'a mut dyn FnMut(u64) -> f32,
    pub velocity: &'a mut dyn FnMut(u64) -> Position,
    pub position: &'a mut dyn FnMut(u64) -> Position,
    pub manager_blocked: bool,
    pub try_height: &'a mut dyn FnMut(&Position, &mut f32) -> bool,
    pub queued: &'a mut dyn FnMut() -> bool,
    pub direct: &'a mut dyn FnMut(f32, Position),
    pub queue_a: &'a mut dyn FnMut(f32, Position),
    pub factory_create: &'a mut dyn FnMut(Position, f32),
    pub queue_b: &'a mut dyn FnMut(f32, Position),
    pub speed_factor: f32,
    pub rise_setting: &'a mut dyn FnMut() -> f32,
    pub cooldown_value: f32,
}

impl SplashOwner {
    pub fn splash(&mut self, actor: Option<u64>, height: f32, ops: &mut SplashOps) {
        let actor = match actor {
            None => return,
            Some(a) => a,
        };
        if self.cooldown > 0.0 {
            return;
        }
        let flags = (ops.part_flags)(actor).unwrap_or(0);
        if (flags & 0x7f) == 8 {
            return;
        }
        let base = (ops.base_size)(actor);
        let velocity = (ops.velocity)(actor);
        let z = velocity.z;
        let speed = z.abs();
        if speed < 0.001 {
            return;
        }
        let mut size = speed * ops.speed_factor + base;
        if z > 0.0 {
            size *= (ops.rise_setting)();
        }
        let mut position = (ops.position)(actor);
        let mut water = height;
        if !ops.manager_blocked && (ops.try_height)(&position, &mut water) && water > height {
            return;
        }
        position.z = height;
        if !(ops.queued)() {
            (ops.direct)(size, position);
        } else {
            (ops.queue_a)(size, position);
        }
        if !(ops.queued)() {
            (ops.factory_create)(position, 0.01);
        } else {
            (ops.queue_b)(0.01, position);
        }
        self.cooldown = ops.cooldown_value;
    }
}

// ---- wind speed update from current and next weather ----

pub struct WeatherRecord {
    pub fields: [i32; 46],
    pub wind_speed: u8,
}

impl WeatherRecord {
    pub fn wind_speed(&self) -> f32 {
        0.0 + (1.0 - 0.0) * (self.wind_speed as f32 * (1.0 / 255.0))
    }
}

pub struct SkyWind {
    pub fields: [i32; 4],
    pub current: Option<WeatherRecord>,
    pub next: Option<WeatherRecord>,
    pub rest: [i32; 46],
    pub wind_speed: f32,
    pub tail: [i32; 5],
    pub transition: f32,
    pub mode: i32,
}

pub struct WindGlobals {
    pub pair: (i32, i32),
    pub wind: f32,
    pub vector: (f32, f32),
}

pub fn update_wind(
    sky: &mut SkyWind,
    globals: &mut WindGlobals,
    global_pair: (i32, i32),
    time_value: f32,
    factor: f64,
    length: f32,
    table_a: &[f32; 512],
    table_b: &[f32; 512],
    phase_factor: f64,
) {
    if let Some(current) = &sky.current {
        if sky.mode == 3 || sky.mode == 2 {
            sky.wind_speed = current.wind_speed();
            if let Some(next) = &sky.next {
                sky.wind_speed *= sky.transition;
                sky.wind_speed =
                    sky.wind_speed + next.wind_speed() * (1.0 - sky.transition);
            }
            globals.pair = global_pair;
            globals.wind = sky.wind_speed;
            let t = (time_value as f64 / 3600.0 * 6.28318f64 * factor) as f32;
            let scale = 512.0 / length as f64;
            let x = table_a[((t as f64 * scale) as i32 & 0x1ff) as usize] * factor as f32;
            let u = t as f64 * phase_factor;
            let y = table_b[((scale * u) as i32 & 0x1ff) as usize] * factor as f32;
            globals.vector = (x, y);
        }
    }
}

// ---- get or add a collidable entry ----

pub struct CollidableEntry {
    pub fields: [u32; 4],
    pub link_flags: u32,
    pub link_next: Option<usize>,
    pub link_pad: u32,
    pub link_key: u32,
    pub rest: [u32; 12],
    pub data: Vec<u64>,
    pub capacity: usize,
}

pub struct CollidableOwner {
    pub fields: [u32; 5],
    pub entries: Vec<CollidableEntry>,
    pub head: Option<usize>,
}

impl CollidableOwner {
    pub fn get_or_add(
        &mut self,
        key: u32,
        value: u64,
        flags: u32,
        search: &mut dyn FnMut(&[u64], usize, u64) -> i32,
        grow: &mut dyn FnMut(&mut CollidableEntry) -> usize,
        create_entry: &mut dyn FnMut(u32, u64) -> CollidableEntry,
    ) -> usize {
        let mut found = None;
        let mut link = self.head;
        while let Some(index) = link {
            if self.entries[index].link_key == key {
                found = Some(index);
                break;
            }
            link = self.entries[index].link_next;
        }
        if let Some(entry_index) = found {
            let count = self.entries[entry_index].data.len();
            if search(&self.entries[entry_index].data, count, value) == -1 {
                let slot = grow(&mut self.entries[entry_index]);
                if slot >= self.entries[entry_index].data.len() {
                    self.entries[entry_index].data.push(value);
                } else {
                    self.entries[entry_index].data[slot] = value;
                }
            }
            return entry_index;
        }
        let mut entry = create_entry(key, value);
        entry.link_flags |= flags;
        entry.link_next = self.head;
        let index = self.entries.len();
        self.entries.push(entry);
        self.head = Some(index);
        index
    }
}

// ---- register a receiver in its table ----

pub struct ReceiverTable {
    pub slot_00: i32,
    pub slot_04: i32,
    pub data: Vec<Option<u64>>,
    pub slot_0c: i32,
    pub count: i32,
}

pub struct RegisterOwner {
    pub fields: [i32; 8],
    pub marker: u16,
    pub id: u64,
}

pub fn register_receiver(
    owner: &RegisterOwner,
    value: Option<u64>,
    table_for: &mut dyn FnMut(u64, u64) -> Option<ReceiverTable>,
    notify_index: &mut dyn FnMut(i32),
    flush: &mut dyn FnMut(),
    global_notify: &mut dyn FnMut(),
) {
    let value = match value {
        None => return,
        Some(v) => v,
    };
    if owner.marker == 0xffff {
        return;
    }
    let table = match table_for(value, owner.id) {
        None => return,
        Some(t) => t,
    };
    let marker_index = owner.marker as usize;
    if table.data.get(marker_index) == Some(&Some(owner.id)) {
        notify_index(marker_index as i32);
    } else {
        let mut index = 0;
        while index < table.count {
            if table.data.get(index as usize) == Some(&Some(owner.id)) {
                notify_index(index);
                break;
            }
            index += 1;
        }
    }
    flush();
    global_notify();
}

// ---- drain the pending effect queue ----

#[derive(Clone, Copy)]
pub struct QueueEntry {
    pub source: Option<usize>,
    pub value: f32,
    pub owner: Option<u64>,
}

pub struct QueueSource {
    pub field_00: i32,
    pub field_04: i32,
    pub id: i32,
}

pub struct QueueRecord {
    pub field_00: i32,
    pub field_04: i32,
    pub field_08: i32,
}

pub struct QueueObject {
    pub table: Vec<u64>,
    pub field_04: i32,
    pub flags: u32,
}

pub struct QueueNode {
    pub entry: Option<QueueEntry>,
    pub next: Option<usize>,
}

pub struct PendingQueue {
    pub table: u64,
    pub nodes: Vec<QueueNode>,
    pub head: usize,
    pub freed_nodes: Vec<usize>,
}

pub struct QueueOps<'a> {
    pub exhausted: &'a mut dyn FnMut(&PendingQueue) -> bool,
    pub lookup_record: &'a mut dyn FnMut(i32) -> Option<QueueRecord>,
    pub get_object: &'a mut dyn FnMut(i32) -> Option<QueueObject>,
    pub set_owner: &'a mut dyn FnMut(&QueueObject, Option<u64>),
    pub apply: &'a mut dyn FnMut(&QueueObject, f32, i32),
    pub manager_apply: &'a mut dyn FnMut(&QueueObject, f32, i32),
    pub queued: &'a mut dyn FnMut() -> bool,
    pub global_actor: Option<u64>,
    pub actor_effect: &'a mut dyn FnMut(u64, i32, f32, i32),
    pub effect_value: f32,
    pub release_entry: &'a mut dyn FnMut(&QueueEntry),
}

impl PendingQueue {
    pub fn remove_head(&mut self) -> Option<QueueEntry> {
        let head = self.head;
        let following = self.nodes[head].next;
        let entry = self.nodes[head].entry;
        if let Some(following) = following {
            self.nodes[head].next = self.nodes[following].next;
            self.nodes[head].entry = self.nodes[following].entry;
            self.nodes[following].next = None;
            self.freed_nodes.push(following);
        } else {
            self.nodes[head].entry = None;
        }
        entry
    }

    pub fn drain(&mut self, sources: &[QueueSource], ops: &mut QueueOps) {
        loop {
            if (ops.exhausted)(self) {
                break;
            }
            let entry = match self.remove_head() {
                Some(e) => e,
                None => continue,
            };
            if let Some(source_index) = entry.source {
                if entry.value > 0.0 {
                    let source = &sources[source_index];
                    let record = if source.id != 0 {
                        (ops.lookup_record)(source.id)
                    } else {
                        None
                    };
                    let resolved = record.map(|r| r.field_08).unwrap_or(0);
                    if resolved != 0 {
                        if let Some(object) = (ops.get_object)(resolved) {
                            (ops.set_owner)(&object, entry.owner);
                            if !(ops.queued)() {
                                (ops.apply)(&object, entry.value, 0);
                            } else {
                                (ops.manager_apply)(&object, entry.value, 0);
                            }
                            if ((object.flags >> 23) & 1) != 0 {
                                if let Some(owner) = entry.owner {
                                    if Some(owner) == ops.global_actor {
                                        if let Some(actor) = ops.global_actor {
                                            (ops.actor_effect)(
                                                actor,
                                                10,
                                                ops.effect_value,
                                                0,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            (ops.release_entry)(&entry);
        }
    }
}
