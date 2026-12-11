pub fn g006d4340_fn_0(env: &mut Env, text: u32) -> () {
    let mut length: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (length as u32)) { 6 } else { 0 };
    }
    3 => {
    let __t1 = (32 as i8);
    env.set_fix::<i8>((text + ((i as u32) * 1)), __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = ((if ((env.fix::<i8>(text + ((i as u32) * 1)) as i32) == (34 as i32)) { 39 } else { 32 }) as i8);
    env.set_fix::<i8>((text + ((i as u32) * 1)), __t2);
    __pc = 1;
    }
    5 => {
    __pc = if (({ let __a = env.lit_str(&[9, 92, 47, 58, 42, 60, 62, 63, 124, 34]); let __c = (env.fix::<i8>(text + ((i as u32) * 1)) as u8); let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); if __x == __c { break __a + __i; } if __x == 0 { break PTR_NULL; } __i += 1; } }) != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    __pc = if ((env.fix::<i8>(text + ((i as u32) * 1)) as i32) < (0 as i32)) { 3 } else { 5 };
    }
    7 => {
    i = (0 as u32);
    __pc = 2;
    }
    8 => {
    length = (env.fix_strlen(text) as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
