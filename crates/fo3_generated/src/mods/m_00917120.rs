pub fn g00917120_m_add4_1(env: &mut Env, this_: u32, a: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 12) as f64), (env.fix::<f32>(a + 12) as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(a + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(a + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(a + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00917120_m_setCross_2(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
    let mut nx: f32 = 0.0;
    let mut ny: f32 = 0.0;
    let mut nz: f32 = 0.0;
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
    let __t2 = nz;
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ny;
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = nx;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    nz = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 4) as f64)), env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 0) as f64))) as f32);
    __pc = 4;
    }
    6 => {
    ny = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 0) as f64)), env.x87_mul((env.fix::<f32>(a + 0) as f64), (env.fix::<f32>(b + 8) as f64))) as f32);
    __pc = 5;
    }
    7 => {
    nx = (env.x87_sub(env.x87_mul((env.fix::<f32>(a + 4) as f64), (env.fix::<f32>(b + 8) as f64)), env.x87_mul((env.fix::<f32>(a + 8) as f64), (env.fix::<f32>(b + 4) as f64))) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00917120_m_FUN_00917120_0(env: &mut Env, this_: u32, in_: u32, out: u32) -> () {
    let d: u32 = env.alloc(16);
    let mut __pc: u32 = 6;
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
    let __t1 = (env.x87_sub((env.fix::<f32>(in_ + 8) as f64), (env.fix::<f32>((this_ + 304) + 8) as f64)) as f32);
    env.set_fix::<f32>(d + 8, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(in_ + 4) as f64), (env.fix::<f32>((this_ + 304) + 4) as f64)) as f32);
    env.set_fix::<f32>(d + 4, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(in_ + 0) as f64), (env.fix::<f32>((this_ + 304) + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 0, __t3);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
