pub fn g00554cb0_m_FUN_00554cb0_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (this_ + 308);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(this_ + 404);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 404) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
