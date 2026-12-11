pub fn g00dd4b40_m_SetValues_0(env: &mut Env, this_: u32, auiValues: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(auiValues + ((5 as u32) * 4));
    env.set_fix::<u32>(this_ + 52, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(auiValues + ((4 as u32) * 4));
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(auiValues + ((3 as u32) * 4));
    env.set_fix::<u32>(this_ + 44, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<u32>(auiValues + ((2 as u32) * 4));
    env.set_fix::<u32>(this_ + 40, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<u32>(auiValues + ((1 as u32) * 4));
    env.set_fix::<u32>(this_ + 36, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<u32>(auiValues + ((0 as u32) * 4));
    env.set_fix::<u32>(this_ + 32, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
