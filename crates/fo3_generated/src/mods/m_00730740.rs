pub fn g00730740_m_FUN_00730740_0(env: &mut Env, this_: u32) -> bool {
    let mut i: i32 = 0;
    let mut __pc: u32 = 8;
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
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((g00730740_vdisp_1(env, this_) as f64) < (0.0f64 as f64)) { 2 } else { 1 };
    }
    4 => {
    i = ((i) - 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as i32) > (0 as i32)) { 7 } else { 3 };
    }
    6 => {
    return false;
    __pc = 4;
    }
    7 => {
    __pc = if (env.fix::<u8>((this_ + 1024) + ((i as u32) * 1)) != 0) { 6 } else { 4 };
    }
    8 => {
    i = 5;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00730740_vdisp_1(env: &mut Env, obj: u32) -> f32 {
    let __v = env.fix::<u32>(obj);

    0.0
}
