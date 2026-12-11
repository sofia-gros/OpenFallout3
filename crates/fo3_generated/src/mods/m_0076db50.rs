pub fn g0076db50_m_FUN_0076db50_0(env: &mut Env, this_: u32, k: u8) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((this_ + 1980) + ((k as u32) * 8));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((k as i32) >= (37 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
