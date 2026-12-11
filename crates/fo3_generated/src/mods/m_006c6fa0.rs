pub fn g006c6fa0_m_FUN_006c6fa0_0(env: &mut Env, this_: u32) -> bool {
    let mut node: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(this_ + 8) != 0);
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if (node != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    node = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
