pub fn g00a56a80_m_FUN_00a56a80_0(env: &mut Env, this_: u32, out: u32) -> u32 {
    let mut src: u32 = 0;
    let mut dst: u32 = 0;
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 13;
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
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (n as i32)) { 9 } else { 1 };
    }
    4 => {
    dst = env.ptr_add(dst, 16);
    __pc = 2;
    }
    5 => {
    src = env.ptr_add(src, 16);
    __pc = 4;
    }
    6 => {
    let __t1 = (env.x87_add((env.fix::<f32>(src + 12) as f64), (env.fix::<f32>((this_ + 32) + 12) as f64)) as f32);
    env.set_fix::<f32>(dst + 12, __t1);
    __pc = 5;
    }
    7 => {
    let __t2 = (env.x87_add((env.fix::<f32>(src + 8) as f64), (env.fix::<f32>((this_ + 32) + 8) as f64)) as f32);
    env.set_fix::<f32>(dst + 8, __t2);
    __pc = 6;
    }
    8 => {
    let __t3 = (env.x87_add((env.fix::<f32>(src + 4) as f64), (env.fix::<f32>((this_ + 32) + 4) as f64)) as f32);
    env.set_fix::<f32>(dst + 4, __t3);
    __pc = 7;
    }
    9 => {
    let __t4 = (env.x87_add((env.fix::<f32>(src + 0) as f64), (env.fix::<f32>((this_ + 32) + 0) as f64)) as f32);
    env.set_fix::<f32>(dst + 0, __t4);
    __pc = 8;
    }
    10 => {
    i = 0;
    __pc = 3;
    }
    11 => {
    n = g00a56a80_vdisp_1(env, env.fix::<u32>(this_ + 24));
    __pc = 10;
    }
    12 => {
    dst = out;
    __pc = 11;
    }
    13 => {
    src = g00a56a80_vdisp_2(env, env.fix::<u32>(this_ + 24), out);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00a56a80_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00a56a80_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
