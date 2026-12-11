pub fn g00a50610_m_FUN_00a50610_0(env: &mut Env, this_: u32, flag: u16) -> bool {
    let mut r: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return (!((0 as u32) < (r as u32)));
    __pc = 1;
    }
    3 => {
    r = g00a50610_vdisp_1(env, this_, (0 as u32));
    __pc = 2;
    }
    4 => {
    __pc = if ((0 as i32) == (flag as i32)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a50610_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
