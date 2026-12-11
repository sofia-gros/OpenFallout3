pub fn g006c7e40_m_FUN_006c7e40_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<u32>(this_ + 32) != PTR_NULL) && (env.fix::<i32>(env.fix::<u32>(this_ + 32) + 0) != 0))) as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(this_ + 32) + 4);
    env.set_fix::<u32>(this_ + 32, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 32) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
