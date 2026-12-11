pub fn g00a92020_m_FUN_00a92020_0(env: &mut Env, this_: u32, pObject: u32) -> bool {
    let mut pExtra: u32 = 0;
    let mut __pc: u32 = 12;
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
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<f32>((this_ + 12) + ((3 as u32) * 4)) as f64) != (env.fix::<f32>((pExtra + 12) + ((3 as u32) * 4)) as f64)) { 3 } else { 2 };
    }
    5 => {
    return false;
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<f32>((this_ + 12) + ((2 as u32) * 4)) as f64) != (env.fix::<f32>((pExtra + 12) + ((2 as u32) * 4)) as f64)) { 5 } else { 4 };
    }
    7 => {
    return false;
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<f32>((this_ + 12) + ((1 as u32) * 4)) as f64) != (env.fix::<f32>((pExtra + 12) + ((1 as u32) * 4)) as f64)) { 7 } else { 6 };
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if ((env.fix::<f32>((this_ + 12) + ((0 as u32) * 4)) as f64) != (env.fix::<f32>((pExtra + 12) + ((0 as u32) * 4)) as f64)) { 9 } else { 8 };
    }
    11 => {
    pExtra = (pObject as u32);
    __pc = 10;
    }
    12 => {
    __pc = if (pObject != PTR_NULL) { 11 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
