pub fn g009232c0_fn_0(env: &mut Env, a: u32, b: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ({ let __a = a; let __b = b; let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
