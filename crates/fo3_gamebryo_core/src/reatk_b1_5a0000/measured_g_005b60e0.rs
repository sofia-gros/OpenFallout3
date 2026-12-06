// ---- 0x005b60e0: simple decal constructor ------------------------------------------
// Trace: base constructed with (properties.cell, lifetime); the color
// member starts at (0,0,0). Assignments follow canon order (see body). The
// global cache is initialised once (when -1, from the other global). The
// angle converts with the identified factor 0.017453292 and its cosine is
// cached globally, clamped below at 0.01.
#[derive(Clone, Copy, Default)]
pub struct DecalProperties {
    pub cell: usize,
    pub material: usize,
    pub texture: usize,
    pub flag71: u8,
    pub flag78: u8,
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub opacity: f32,
    pub flag70: u8,
    pub angle: f32,
    pub flag73: u8,
    pub width: f32,
    pub flag76: u8,
    pub flag74: u8,
    pub flag75: u8,
    pub height: f32,
    pub color: [f32; 3],
    pub flag77: u8,
    pub flag79: u8,
}

pub struct DecalGlobals {
    pub cache_value: i32,
    pub cache_source: i32,
    pub cos_cache: f32,
}

#[derive(Default)]
pub struct SimpleDecal {
    pub unk18: bool,
    pub flag2d: u8,
    pub unk19: bool,
    pub unk1a: bool,
    pub material: usize,
    pub context: usize,
    pub texture: usize,
    pub second_node: usize,
    pub flag2c: u8,
    pub flag2e: u8,
    pub unkc4: i32,
    pub unkc8: i32,
    pub origin: [f32; 3],
    pub direction: [f32; 3],
    pub red: f32,
    pub green: f32,
    pub blue: f32,
    pub opacity: f32,
    pub flag124: u8,
    pub unk1c: i32,
    pub first_node: usize,
    pub flag125: u8,
    pub width: f32,
    pub flag12c: u8,
    pub flag12d: u8,
    pub flag12e: u8,
    pub height: f32,
    pub color: [f32; 3],
    pub flag140: u8,
    pub flag141: u8,
}

// 0x005b60e0
pub fn construct_simple_decal<S: FnMut(usize, f32)>(
    mut base_ctor: S,
    context: usize,
    lifetime: f32,
    properties: &DecalProperties,
    globals: &mut DecalGlobals,
) -> SimpleDecal {
    base_ctor(properties.cell, lifetime);
    let mut o = SimpleDecal { color: [0.0, 0.0, 0.0], ..Default::default() };
    o.unk18 = false;
    o.flag2d = 0;
    o.unk19 = false;
    o.unk1a = false;
    o.material = properties.material;
    if globals.cache_value == -1 {
        globals.cache_value = globals.cache_source;
    }
    o.context = context;
    o.texture = properties.texture;
    o.second_node = 0;
    o.flag2c = properties.flag71;
    o.flag2e = properties.flag78;
    o.unkc4 = 0;
    o.unkc8 = 0;
    o.origin = properties.origin;
    o.direction = properties.direction;
    o.red = properties.red;
    o.green = properties.green;
    o.blue = properties.blue;
    o.opacity = properties.opacity;
    o.flag124 = properties.flag70;
    o.unk1c = 0;
    o.first_node = 0;
    let radians = properties.angle * 0.017453292f32;
    globals.cos_cache = radians.cos();
    if globals.cos_cache < 0.01 {
        globals.cos_cache = 0.01;
    }
    o.flag125 = properties.flag73;
    o.width = properties.width;
    o.flag12c = properties.flag76;
    o.flag12d = properties.flag74;
    o.flag12e = properties.flag75;
    o.height = properties.height;
    o.color = properties.color;
    o.flag140 = properties.flag77;
    o.flag141 = properties.flag79;
    o
}
