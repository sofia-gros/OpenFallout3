pub fn g00a36f10_m_Equals_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 15;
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
    __pc = if ((env.fix::<f32>(this_ + 16) as f64) != (env.fix::<f32>(other + 16) as f64)) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(this_ + 12) as u8) != (env.fix::<u8>(other + 12) as u8)) { 4 } else { 3 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<f32>(this_ + 8) as f64) != (env.fix::<f32>(other + 8) as f64)) { 6 } else { 5 };
    }
    8 => {
    return false;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<f32>(this_ + 4) as f64) != (env.fix::<f32>(other + 4) as f64)) { 8 } else { 7 };
    }
    10 => {
    return false;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<u32>(this_ + 0) != 0) && (!g00a36f10_vdisp_1(env, env.fix::<u32>(this_ + 0), env.fix::<u32>(other + 0)))) { 10 } else { 9 };
    }
    12 => {
    return false;
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<u32>(this_ + 0) == 0) && (env.fix::<u32>(other + 0) != 0)) { 12 } else { 11 };
    }
    14 => {
    return false;
    __pc = 13;
    }
    15 => {
    __pc = if ((env.fix::<u32>(this_ + 0) != 0) && (env.fix::<u32>(other + 0) == 0)) { 14 } else { 13 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a36f10_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
