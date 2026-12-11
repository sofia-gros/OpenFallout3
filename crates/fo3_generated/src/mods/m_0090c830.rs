pub fn g0090c830_m_FUN_0090c830_0(env: &mut Env, this_: u32, shape: u32, extents: u32) -> () {
    let aabb: u32 = env.alloc(32);
    let mut ex: f32 = 0.0;
    let mut ey: f32 = 0.0;
    let mut ez: f32 = 0.0;
    let c: u32 = env.alloc(16);
    let d: u32 = env.alloc(16);
    let mut r: f32 = 0.0;
    let mut half: f32 = 0.0;
    let mut l: f32 = 0.0;
    let mut __pc: u32 = 24;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((l as f64), (half as f64)) as f32);
    env.set_fix::<f32>(this_ + 384, __t1);
    __pc = 0;
    }
    2 => {
    l = (((((((((env.fix::<f32>(d + 0) as f64) as f64) * (env.fix::<f32>(d + 0) as f64)) as f64) + ((((env.fix::<f32>(d + 4) as f64) as f64) * (env.fix::<f32>(d + 4) as f64)) as f64)) as f64) + ((((env.fix::<f32>(d + 8) as f64) as f64) * (env.fix::<f32>(d + 8) as f64)) as f64)) as f32)).sqrt();
    __pc = 1;
    }
    3 => {
    half = (((r as f64) * (0.5f64 as f64)) as f32);
    __pc = 2;
    }
    4 => {
    r = ((env.x87_add(env.x87_add(env.x87_mul((ex as f64), (ex as f64)), env.x87_mul((ey as f64), (ey as f64))), env.x87_mul((ez as f64), (ez as f64))) as f32)).sqrt();
    __pc = 3;
    }
    5 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(c + 8) as f64), (env.fix::<f32>((this_ + 352) + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t2);
    __pc = 4;
    }
    6 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(c + 4) as f64), (env.fix::<f32>((this_ + 352) + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t3);
    __pc = 5;
    }
    7 => {
    let __t4 = (env.x87_sub((env.fix::<f32>(c + 0) as f64), (env.fix::<f32>((this_ + 352) + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t4);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    let __t5 = (((env.fix::<f32>(c + 8) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(c + 8, __t5);
    __pc = 8;
    }
    10 => {
    let __t6 = (((env.fix::<f32>(c + 4) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(c + 4, __t6);
    __pc = 9;
    }
    11 => {
    let __t7 = (((env.fix::<f32>(c + 0) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(c + 0, __t7);
    __pc = 10;
    }
    12 => {
    let __t8 = (env.x87_add((env.fix::<f32>((aabb + 0) + 8) as f64), (env.fix::<f32>((aabb + 16) + 8) as f64)) as f32);
    env.set_fix::<f32>(c + 8, __t8);
    __pc = 11;
    }
    13 => {
    let __t9 = (env.x87_add((env.fix::<f32>((aabb + 0) + 4) as f64), (env.fix::<f32>((aabb + 16) + 4) as f64)) as f32);
    env.set_fix::<f32>(c + 4, __t9);
    __pc = 12;
    }
    14 => {
    let __t10 = (env.x87_add((env.fix::<f32>((aabb + 0) + 0) as f64), (env.fix::<f32>((aabb + 16) + 0) as f64)) as f32);
    env.set_fix::<f32>(c + 0, __t10);
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    let __t11 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 12) as f64), (env.fix::<f32>((aabb + 0) + 12) as f64)) as f32);
    env.set_fix::<f32>(extents + 12, __t11);
    __pc = 15;
    }
    17 => {
    let __t12 = ez;
    env.set_fix::<f32>(extents + 8, __t12);
    __pc = 16;
    }
    18 => {
    ez = (env.x87_sub((env.fix::<f32>((aabb + 16) + 8) as f64), (env.fix::<f32>((aabb + 0) + 8) as f64)) as f32);
    __pc = 17;
    }
    19 => {
    let __t13 = ey;
    env.set_fix::<f32>(extents + 4, __t13);
    __pc = 18;
    }
    20 => {
    ey = (env.x87_sub((env.fix::<f32>((aabb + 16) + 4) as f64), (env.fix::<f32>((aabb + 0) + 4) as f64)) as f32);
    __pc = 19;
    }
    21 => {
    let __t14 = ex;
    env.set_fix::<f32>(extents + 0, __t14);
    __pc = 20;
    }
    22 => {
    ex = (env.x87_sub((env.fix::<f32>((aabb + 16) + 0) as f64), (env.fix::<f32>((aabb + 0) + 0) as f64)) as f32);
    __pc = 21;
    }
    23 => {
    __pc = 22;
    }
    24 => {
    __pc = 23;
    }
    _ => { break; }
    }
    }
}

pub fn g0090c830_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: f32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
