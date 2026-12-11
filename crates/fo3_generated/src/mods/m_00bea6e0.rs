pub fn g00bea6e0_fn_0(env: &mut Env, name: u32) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i8>(name + ((0 as u32) * 1)) as i32) == (95 as i32)) || ((({ let __a = name; let __b = env.lit_str(&[38, 95]); let __n = 2 as u32; let mut __i: u32 = 0; let mut __r: i32 = 0; while __i < __n { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { __r = (__x as i32) - (__y as i32); break; } __i += 1; } __r }) as i32) == (0 as i32))) { 2 } else { 1 };
    }
    4 => {
    __pc = if ((name != PTR_NULL) && (env.fix::<i8>(name + ((0 as u32) * 1)) != 0)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
