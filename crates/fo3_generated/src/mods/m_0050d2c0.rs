pub fn g0050d2c0_m_FUN_0050d2c0_0(env: &mut Env, this_: u32, other: u32) -> u8 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((({ let __a = (this_ as u32); let __b = (other as u32); let __n = 36 as u32; let mut __i: u32 = 0; let mut __r: i32 = 0; while __i < __n { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { __r = (__x as i32) - (__y as i32); break; } __i += 1; } __r }) as i32) != (0 as i32))) as u8);
    __pc = 0;
    }
    2 => {
    return ((true) as u8);
    __pc = 1;
    }
    3 => {
    __pc = if (!(other != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
