pub fn g005fcbf0_m_FUN_005fcbf0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 20) + 4));
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u32>(this_ + 20) != PTR_NULL) && (((env.fix::<u8>(this_ + 38) as i32) & (1 as i32)) != 0)) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<u32>(this_ + 16);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
