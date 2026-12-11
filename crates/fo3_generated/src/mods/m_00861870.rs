pub fn g00861870_m_Equals_0(env: &mut Env, this_: u32, pkObject: u32) -> bool {
    let mut pkLOD: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 12;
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
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 32) as u32)) { 7 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<f32>((env.fix::<u32>(pkLOD + 36) + ((i as u32) * 16)) + 4) as f64) != (env.fix::<f32>((env.fix::<u32>(this_ + 36) + ((i as u32) * 16)) + 4) as f64)) { 4 } else { 2 };
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<f32>((env.fix::<u32>(pkLOD + 36) + ((i as u32) * 16)) + 0) as f64) != (env.fix::<f32>((env.fix::<u32>(this_ + 36) + ((i as u32) * 16)) + 0) as f64)) { 6 } else { 5 };
    }
    8 => {
    let __t2 = (0 as u32);
    i = __t2;
    __pc = 3;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    pkLOD = (pkObject as u32);
    __pc = 9;
    }
    11 => {
    return false;
    __pc = 10;
    }
    12 => {
    __pc = if ((env.fix::<u32>(this_ + 32) as u32) != (env.fix::<u32>((pkObject as u32) + 32) as u32)) { 11 } else { 10 };
    }
    _ => { break; }
    }
    }
    return false;
}
