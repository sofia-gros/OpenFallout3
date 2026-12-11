pub fn g00a5f970_m_FUN_00a5f970_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 7;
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
    return env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 60) + 88));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 60) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    return env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 56) + 104));
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 56) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 36) + 16);
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<u32>(this_ + 36) != PTR_NULL) { 6 } else { 5 };
    }
    _ => { break; }
    }
    }
    return 0;
}
