pub fn g006c65d0_m_FUN_006c65d0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 5;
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
    __pc = if ((env.fix::<u32>(this_ + 8) != PTR_NULL) && (env.fix::<u32>(env.fix::<u32>(this_ + 8) + 0) != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + 4);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
    return 0;
}
