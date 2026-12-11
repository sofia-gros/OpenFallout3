pub fn g0091dbd0_m_Dot_1(env: &mut Env, this_: u32, o: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(o + 0) as f64), (env.fix::<f32>(this_ + 0) as f64)), env.x87_mul((env.fix::<f32>(o + 4) as f64), (env.fix::<f32>(this_ + 4) as f64))), env.x87_mul((env.fix::<f32>(o + 8) as f64), (env.fix::<f32>(this_ + 8) as f64))) as f32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0091dbd0_m_FUN_0091dbd0_0(env: &mut Env, this_: u32, count: i32, v: u32) -> () {
    let mut p: u32 = 0;
    let mut i: i32 = 0;
    let mut d: f32 = 0.0;
    let mut dot: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 2;
    }
    2 => {
    i = ((i) - 1);
    __pc = if ((((i) - 1) as i32) >= (0 as i32)) { 7 } else { 0 };
    }
    3 => {
    p = env.ptr_add(p, 64);
    __pc = 1;
    }
    4 => {
    let __t1 = (env.x87_mul((d as f64), (-(dot as f64))) as f32);
    env.set_fix::<f32>(p + 28, __t1);
    __pc = 3;
    }
    5 => {
    dot = g0091dbd0_m_Dot_1(env, (p + 16), v);
    __pc = 4;
    }
    6 => {
    d = env.fix::<f32>(p + 12);
    __pc = 5;
    }
    7 => {
    let __t2 = env.fix::<f32>(p + 28);
    env.set_fix::<f32>(p + 12, __t2);
    __pc = 6;
    }
    8 => {
    i = count;
    __pc = 2;
    }
    9 => {
    p = this_;
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
