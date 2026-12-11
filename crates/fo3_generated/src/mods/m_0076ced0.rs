pub fn g0076ced0_m_FUN_0076ced0_0(env: &mut Env, this_: u32, kind: i32, v: f32) -> bool {
    let mut __pc: u32 = 7;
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
    __pc = if (((kind as i32) == (16 as i32)) || (((kind as i32) > (24 as i32)) && ((kind as i32) <= (1 as i32)))) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 1;
    }
    5 => {
    __pc = if (((v as f64) > (0.0f32 as f64)) && ((kind as i32) == (54 as i32))) { 4 } else { 1 };
    }
    6 => {
    __pc = if ((v as f64) < (0.0f32 as f64)) { 3 } else { 5 };
    }
    7 => {
    __pc = if g0076ced0_vdisp_1(env, (this_ + 140)) { 6 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0076ced0_vdisp_1(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
