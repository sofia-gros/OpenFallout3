pub fn g0041e0b0_m_FUN_0041e0b0_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut sequenceData: u32 = 0;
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
    __pc = if ((({ let __a = env.fix::<u32>(this_ + 24); let __b = env.fix::<u32>(sequenceData + 24); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if (!(sequenceData != PTR_NULL)) { 4 } else { 3 };
    }
    6 => {
    sequenceData = (other as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
