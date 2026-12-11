pub fn g00916fc0_m_FUN_00916fc0_0(env: &mut Env, this_: u32, center: u32) -> () {
    let aabb: u32 = env.alloc(32);
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((env.x87_add((env.fix::<f32>((aabb + 16) + 12) as f64), (env.fix::<f32>((aabb + 0) + 12) as f64)) as f32) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(center + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((((env.x87_add((env.fix::<f32>((aabb + 16) + 8) as f64), (env.fix::<f32>((aabb + 0) + 8) as f64)) as f32) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(center + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((((env.x87_add((env.fix::<f32>((aabb + 0) + 4) as f64), (env.fix::<f32>((aabb + 16) + 4) as f64)) as f32) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(center + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = ((((env.x87_add((env.fix::<f32>((aabb + 16) + 0) as f64), (env.fix::<f32>((aabb + 0) + 0) as f64)) as f32) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>(center + 0, __t4);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00916fc0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: f32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
