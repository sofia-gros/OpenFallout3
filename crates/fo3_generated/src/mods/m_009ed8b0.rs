pub fn g009ed8b0_fn_2(env: &mut Env, o: u32, c0: u32, c1: u32, c2: u32, c3: u32, b: u32) -> () {
    let mut p0: u32 = 0;
    let mut p1: u32 = 0;
    let mut p2: u32 = 0;
    let mut p3: u32 = 0;
    let mut v0: f32 = 0.0;
    let mut v1: f32 = 0.0;
    let mut v2: f32 = 0.0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(o + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(p0 + ((2 as u32) * 4)) as f64), (v0 as f64)), env.x87_mul((env.fix::<f32>(p1 + ((2 as u32) * 4)) as f64), (v1 as f64))), env.x87_mul((env.fix::<f32>(p2 + ((2 as u32) * 4)) as f64), (v2 as f64))), (env.fix::<f32>(p3 + ((2 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(o + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(c0 + 4) as f64), (v0 as f64)), env.x87_mul((env.fix::<f32>(c1 + 4) as f64), (v1 as f64))), env.x87_mul((env.fix::<f32>(p2 + ((1 as u32) * 4)) as f64), (v2 as f64))), (env.fix::<f32>(p3 + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(o + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(p0 + ((0 as u32) * 4)) as f64), (v0 as f64)), env.x87_mul((env.fix::<f32>(p1 + ((0 as u32) * 4)) as f64), (v1 as f64))), env.x87_mul((env.fix::<f32>(p2 + ((0 as u32) * 4)) as f64), (v2 as f64))), (env.fix::<f32>(p3 + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(o + 0, __t4);
    __pc = 3;
    }
    5 => {
    v2 = env.fix::<f32>(b + 8);
    __pc = 4;
    }
    6 => {
    v1 = env.fix::<f32>(b + 4);
    __pc = 5;
    }
    7 => {
    v0 = env.fix::<f32>(b + 0);
    __pc = 6;
    }
    8 => {
    p3 = (c3 + 0);
    __pc = 7;
    }
    9 => {
    p2 = (c2 + 0);
    __pc = 8;
    }
    10 => {
    p1 = (c1 + 0);
    __pc = 9;
    }
    11 => {
    p0 = (c0 + 0);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed8b0_fn_1(env: &mut Env, t: u32, in_: u32, num: i32, out: u32) -> () {
    let c0: u32 = env.alloc(16);
    let c1: u32 = env.alloc(16);
    let c2: u32 = env.alloc(16);
    let c3: u32 = env.alloc(16);
    let mut i: i32 = 0;
    let v: u32 = env.alloc(16);
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) - 1);
    __pc = if ((((i) - 1) as i32) >= (0 as i32)) { 5 } else { 0 };
    }
    2 => {
    env.copy_bytes((out + ((i as u32) * 16)), v, 16);
    __pc = 1;
    }
    3 => {
    let __t1 = env.fix::<f32>((in_ + ((i as u32) * 16)) + 12);
    env.set_fix::<f32>(v + 12, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    i = ((num as i32) - (1 as i32));
    __pc = 5;
    }
    7 => {
    env.copy_bytes(c3, (t + 48), 16);
    __pc = 6;
    }
    8 => {
    env.copy_bytes(c2, (t + 32), 16);
    __pc = 7;
    }
    9 => {
    env.copy_bytes(c1, (t + 16), 16);
    __pc = 8;
    }
    10 => {
    env.copy_bytes(c0, (t + 0), 16);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g009ed8b0_m_FUN_009ed8b0_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let mut in_: u32 = 0;
    let mut num: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    num = g009ed8b0_vdisp_3(env, env.fix::<u32>(this_ + 24));
    __pc = 2;
    }
    4 => {
    in_ = g009ed8b0_vdisp_4(env, env.fix::<u32>(this_ + 24), out);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g009ed8b0_vdisp_3(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g009ed8b0_vdisp_4(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
