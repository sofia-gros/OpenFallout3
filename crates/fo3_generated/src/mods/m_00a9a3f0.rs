pub fn g00a9a3f0_m_MatchesFloatValue_0(env: &mut Env, this_: u32, pObject: u32) -> bool {
    let mut pExtra: u32 = 0;
    let mut __pc: u32 = 6;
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
    __pc = if ((env.fix::<f32>(this_ + 12) as f64) != (env.fix::<f32>((env.ptr_add((pExtra as u32), (12 as i64)) as u32)) as f64)) { 2 } else { 1 };
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if (!(pExtra != PTR_NULL)) { 4 } else { 3 };
    }
    6 => {
    pExtra = (pObject as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
