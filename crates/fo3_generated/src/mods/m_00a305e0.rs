pub fn g00a305e0_m_Equals_0(env: &mut Env, this_: u32, other: u32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((({ let __a = env.fix::<u32>(this_ + 0); let __b = other; let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((other == 0) || (env.fix::<u32>(this_ + 0) == 0)) { 2 } else { 1 };
    }
    4 => {
    return true;
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 0) == other) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return false;
}
