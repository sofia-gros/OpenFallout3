pub fn g00515fc0_m_FUN_00515fc0_0(env: &mut Env, this_: u32, unused1: u32, unused2: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.obj_base(12, 0);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(this_ + 16);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
