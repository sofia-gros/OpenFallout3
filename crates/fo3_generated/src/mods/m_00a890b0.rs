pub fn g00a890b0_m_FUN_00a890b0_0(env: &mut Env, this_: u32, pOther: u32) -> bool {
    let mut i: u32 = 0;
    let mut __pc: u32 = 13;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 5 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<f32>(env.fix::<u32>(this_ + 16) + ((i as u32) * 4)) as f64) != (env.fix::<f32>(env.fix::<u32>(pOther + 16) + ((i as u32) * 4)) as f64)) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    7 => {
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 6 } else { 1 };
    }
    8 => {
    return false;
    __pc = 7;
    }
    9 => {
    __pc = if (((env.fix::<u32>(this_ + 16) != 0) && (env.fix::<u32>(pOther + 16) == 0)) || ((env.fix::<u32>(this_ + 16) == 0) && (env.fix::<u32>(pOther + 16) != 0))) { 8 } else { 7 };
    }
    10 => {
    return false;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<u32>(this_ + 12) as u32) != (env.fix::<u32>(pOther + 12) as u32)) { 10 } else { 9 };
    }
    12 => {
    return false;
    __pc = 11;
    }
    13 => {
    __pc = if (!(pOther != PTR_NULL)) { 12 } else { 11 };
    }
    _ => { break; }
    }
    }
    return false;
}
