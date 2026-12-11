pub fn g00c02d40_m_FUN_00c02d40_0(env: &mut Env, this_: u32) -> f32 {
    let mut pObj: u32 = 0;
    let mut num: f64 = 0.0;
    let mut n: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((num as f64) / (((n as f32) as f64) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    n = g00c02d40_vdisp_1(env, pObj, 0);
    __pc = 1;
    }
    3 => {
    num = (env.fix::<f32>(this_ + 92) as f64);
    __pc = 2;
    }
    4 => {
    pObj = g00c02d40_vdisp_2(env, env.gptr(24));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00c02d40_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00c02d40_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
