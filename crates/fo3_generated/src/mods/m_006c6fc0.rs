pub fn g006c6fc0_m_FUN_006c6fc0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if (env.fix::<u32>(this_ + 8) != PTR_NULL) { env.fix::<i32>(env.fix::<u32>(this_ + 8)) } else { 0 });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
