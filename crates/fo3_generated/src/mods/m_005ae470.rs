pub fn g005ae470_m_FUN_005ae470_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (({ let __a = (other as u32); let __b = (this_ as u32); let __n = 28 as u32; let mut __i: u32 = 0; let mut __r: i32 = 0; while __i < __n { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { __r = (__x as i32) - (__y as i32); break; } __i += 1; } __r }) != 0) { true } else { false });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
