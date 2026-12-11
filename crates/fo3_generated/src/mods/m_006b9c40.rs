pub fn g006b9c40_fn_0(env: &mut Env, src: u32) -> bool {
    let mut chr: u32 = 0;
    let mut state: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if (((state as i32) == (4 as i32)) || ((state as i32) == (6 as i32))) { 2 } else { 1 };
    }
    4 => {
    state = env.fix::<i32>(chr + 252);
    __pc = 3;
    }
    5 => {
    return false;
    __pc = 4;
    }
    6 => {
    __pc = if (!g006b9c40_vdisp_1(env, chr, 0)) { 5 } else { 4 };
    }
    7 => {
    return false;
    __pc = 6;
    }
    8 => {
    __pc = if (!(chr != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    chr = (g006b9c40_vdisp_2(env, src) as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g006b9c40_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g006b9c40_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
