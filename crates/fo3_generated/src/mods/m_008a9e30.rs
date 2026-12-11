pub fn g008a9e30_m_FindItemIndexByName_0(env: &mut Env, this_: u32, pcName: u32) -> u16 {
    let mut us: u16 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u16>(2);
    __pc = 0;
    }
    2 => {
    let __t1 = us;
    us = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((us as u16) < (env.fix::<u16>(this_ + 60) as u16)) { 5 } else { 1 };
    }
    4 => {
    return us;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<u32>(env.fix::<u32>(this_ + 56) + ((us as u32) * 4)) != PTR_NULL) && ((({ let __a = env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 56) + ((us as u32) * 4)) + 8); let __b = pcName; let mut __i: u32 = 0; loop { let __x = env.fix::<u8>(__a + __i); let __y = env.fix::<u8>(__b + __i); if __x != __y { break (__x as i32) - (__y as i32); } if __x == 0 { break 0; } __i += 1; } }) as i32) == (0 as i32))) { 4 } else { 2 };
    }
    6 => {
    us = (0 as u16);
    __pc = 3;
    }
    7 => {
    return env.g::<u16>(2);
    __pc = 6;
    }
    8 => {
    __pc = if (!(pcName != PTR_NULL)) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
    return 0;
}
