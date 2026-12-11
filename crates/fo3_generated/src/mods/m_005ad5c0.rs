pub fn g005ad5c0_m_FUN_005ad5c0_0(env: &mut Env, this_: u32, source: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(source + 4);
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u8>(source + 3);
    env.set_fix::<u8>(this_ + 3, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u8>(source + 2);
    env.set_fix::<u8>(this_ + 2, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<u8>(source + 0);
    env.set_fix::<u8>(this_ + 0, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<u8>(source + 1);
    env.set_fix::<u8>(this_ + 1, __t5);
    __pc = 4;
    }
    6 => {
    __pc = if (source != PTR_NULL) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}
