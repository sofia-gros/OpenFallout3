pub fn g009ed4f0_m_Set_1(env: &mut Env, this_: u32, other: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(other + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(other + 8);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(other + 4);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(other + 0);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed4f0_m_SetTransformedPos_2(env: &mut Env, this_: u32, transform: u32, position: u32) -> () {
    let mut px: f32 = 0.0;
    let mut py: f32 = 0.0;
    let mut pz: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(position + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((transform + 0) + 8) as f64), (px as f64)), env.x87_mul((env.fix::<f32>((transform + 16) + 8) as f64), (py as f64))), env.x87_mul((env.fix::<f32>((transform + 32) + 8) as f64), (pz as f64))), (env.fix::<f32>((transform + 48) + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((transform + 0) + 4) as f64), (px as f64)), env.x87_mul((env.fix::<f32>((transform + 16) + 4) as f64), (py as f64))), env.x87_mul((env.fix::<f32>((transform + 32) + 4) as f64), (pz as f64))), (env.fix::<f32>((transform + 48) + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((transform + 0) + 0) as f64), (px as f64)), env.x87_mul((env.fix::<f32>((transform + 16) + 0) as f64), (py as f64))), env.x87_mul((env.fix::<f32>((transform + 32) + 0) as f64), (pz as f64))), (env.fix::<f32>((transform + 48) + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    pz = env.fix::<f32>(position + 8);
    __pc = 4;
    }
    6 => {
    py = env.fix::<f32>(position + 4);
    __pc = 5;
    }
    7 => {
    px = env.fix::<f32>(position + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed4f0_m_Vector4_3(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed4f0_m_SetRotatedInverseDir_5(env: &mut Env, this_: u32, transform: u32, direction: u32) -> () {
    let mut dx: f32 = 0.0;
    let mut dy: f32 = 0.0;
    let mut dz: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((transform + 32) + 0) as f64), (dx as f64)), env.x87_mul((env.fix::<f32>((transform + 32) + 4) as f64), (dy as f64))), env.x87_mul((env.fix::<f32>((transform + 32) + 8) as f64), (dz as f64))) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((transform + 16) + 0) as f64), (dx as f64)), env.x87_mul((env.fix::<f32>((transform + 16) + 4) as f64), (dy as f64))), env.x87_mul((env.fix::<f32>((transform + 16) + 8) as f64), (dz as f64))) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>((transform + 0) + 0) as f64), (dx as f64)), env.x87_mul((env.fix::<f32>((transform + 0) + 4) as f64), (dy as f64))), env.x87_mul((env.fix::<f32>((transform + 0) + 8) as f64), (dz as f64))) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    dz = env.fix::<f32>(direction + 8);
    __pc = 4;
    }
    6 => {
    dy = env.fix::<f32>(direction + 4);
    __pc = 5;
    }
    7 => {
    dx = env.fix::<f32>(direction + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed4f0_m_FUN_009ed4f0_0(env: &mut Env, this_: u32, direction: u32, vertex: u32) -> () {
    let localDirection: u32 = env.alloc(16);
    let mut shape: u32 = 0;
    let localVertex: u32 = env.alloc(16);
    let worldVertex: u32 = env.alloc(16);
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    g009ed4f0_m_Vector4_3(env, worldVertex);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    g009ed4f0_m_Vector4_3(env, localVertex);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    shape = env.fix::<u32>(this_ + 24);
    __pc = 6;
    }
    8 => {
    g009ed4f0_m_Vector4_3(env, localDirection);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed4f0_vdisp_4(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
