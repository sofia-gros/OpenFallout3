pub fn g00855b90_fn_0(env: &mut Env, pcFileExtension: u32) -> i8 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((({ let __a = pcFileExtension; let __b = env.lit_str(&[46, 110, 105, 102]); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); let __x = if __x >= 65 && __x <= 90 { __x + 32 } else { __x }; let __y = if __y >= 65 && __y <= 90 { __y + 32 } else { __y }; if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32))) as i8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
