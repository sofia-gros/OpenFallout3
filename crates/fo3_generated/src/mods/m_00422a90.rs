pub fn g00422a90_m_FUN_00422a90_0(env: &mut Env, this_: u32, source: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(source + 8);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(source + 4);
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(source + 0);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 2;
    }
    4 => {
    __pc = if (source != PTR_NULL) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}
