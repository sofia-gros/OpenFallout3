pub fn g008f76e0_m_FUN_008f76e0_0(env: &mut Env, this_: u32, a: i32, b: i32) -> bool {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>(this_ + 16) as i32) & (b as i32)) as i32) != (0 as i32));
    __pc = 0;
    }
    2 => {
    return g008f76e0_vdisp_1(env, p, a, b);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = g008f76e0_vdisp_2(env, this_);
    __pc = 3;
    }
    5 => {
    __pc = if ((a as i32) != ((-1) as i32)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g008f76e0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g008f76e0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
