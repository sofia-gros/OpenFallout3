pub fn g0072f820_m_FUN_0072f820_0(env: &mut Env, this_: u32, first: u32, second: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut marker: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return value;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(marker + 24);
    value = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (marker != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    marker = g0072f820_vdisp_1(env, this_, first, second);
    __pc = 3;
    }
    5 => {
    value = env.g::<f32>(57);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g0072f820_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
