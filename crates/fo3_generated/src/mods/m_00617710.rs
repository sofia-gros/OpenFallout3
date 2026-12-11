pub fn g00617710_m_FUN_00617710_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 7;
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
    return (env.fix::<u8>(env.fix::<u32>(this_ + 8) + 284) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(env.fix::<u32>(this_ + 4) != PTR_NULL)) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    return (env.fix::<u8>(env.fix::<u32>(this_ + 4) + 284) as u32);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u32>(this_ + 4) != PTR_NULL) && (!(env.fix::<u32>(this_ + 8) != PTR_NULL))) { 4 } else { 3 };
    }
    6 => {
    return (env.fix::<u8>(env.fix::<u32>(this_ + 4) + 284) as u32);
    __pc = 5;
    }
    7 => {
    __pc = if (((env.fix::<u32>(this_ + 4) != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) && ((env.fix::<u8>(env.fix::<u32>(this_ + 4) + 284) as u8) == (env.fix::<u8>(env.fix::<u32>(this_ + 8) + 284) as u8))) { 6 } else { 5 };
    }
    _ => { break; }
    }
    }
    return 0;
}
