pub fn g0076b7c0_m_FUN_0076b7c0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1;
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (((((env.fix::<u8>((this_ as u32) + ((1765 as u32) * 1)) as i32) == (0 as i32)) && ((env.fix::<u8>((this_ as u32) + ((1764 as u32) * 1)) as i32) == (0 as i32))) && ((env.fix::<u8>((this_ as u32) + ((1766 as u32) * 1)) as i32) == (0 as i32))) && ((env.fix::<u8>((this_ as u32) + ((1767 as u32) * 1)) as i32) == (0 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
