pub fn g00a86280_fn_0(env: &mut Env, apStrA: u32, apStrB: u32) -> i32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ({ let __a = env.fix::<u32>(apStrA); let __b = env.fix::<u32>(apStrB); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } });
    __pc = 0;
    }
    2 => {
    return (-1);
    __pc = 1;
    }
    3 => {
    __pc = if (apStrB == 0) { 2 } else { 1 };
    }
    4 => {
    return 1;
    __pc = 3;
    }
    5 => {
    __pc = if (apStrA == 0) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
