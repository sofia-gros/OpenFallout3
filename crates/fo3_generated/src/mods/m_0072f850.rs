pub fn g0072f850_m_FUN_0072f850_0(env: &mut Env, this_: u32, unused: i32, a: i32, b: i32) -> i8 {
    let mut d: u32 = 0;
    let mut result: i8 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<i8>(d + 28);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (d != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    result = (0 as i8);
    __pc = 3;
    }
    5 => {
    d = g0072f850_vdisp_1(env, this_, a, b);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0072f850_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
