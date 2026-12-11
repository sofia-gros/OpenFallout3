pub fn g00a3f720_m_FUN_00a3f720_0(env: &mut Env, this_: u32, mode: u16) -> bool {
    let mut value: f64 = 0.0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.g::<f64>(5) as f64) != (value as f64));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = 1;
    }
    4 => {
    let __t1 = (env.fix::<f32>(this_ + 40) as f64);
    value = __t1;
    __pc = 3;
    }
    5 => {
    return false;
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<u32>(this_ + 44) as u32) != (0 as u32)) && ((g00a3f720_vdisp_1(env, this_, mode) as u32) > (0 as u32))) { 5 } else { 4 };
    }
    7 => {
    __pc = 1;
    }
    8 => {
    let __t2 = (env.fix::<f32>(this_ + 28) as f64);
    value = __t2;
    __pc = 7;
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if (((env.fix::<u32>(this_ + 44) as u32) != (0 as u32)) && ((g00a3f720_vdisp_1(env, this_, mode) as u32) > (0 as u32))) { 9 } else { 8 };
    }
    11 => {
    __pc = 1;
    }
    12 => {
    let __t3 = (env.fix::<f32>(this_ + 12) as f64);
    value = __t3;
    __pc = 11;
    }
    13 => {
    return false;
    __pc = 12;
    }
    14 => {
    __pc = if (((env.fix::<u32>(this_ + 44) as u32) != (0 as u32)) && ((g00a3f720_vdisp_1(env, this_, mode) as u32) > (0 as u32))) { 13 } else { 12 };
    }
    15 => {
    let __sw: i64 = ((mode as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 14 } else if __sw == ((1 as i64) as i64) { 10 } else if __sw == ((2 as i64) as i64) { 6 } else { 2 };
    }
    16 => {
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a3f720_vdisp_1(env: &mut Env, obj: u32, a0: u16) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
