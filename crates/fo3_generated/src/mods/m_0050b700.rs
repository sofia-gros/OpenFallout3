pub fn g0050b700_m_FUN_0050b700_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (2 as u32);
    env.set_fix::<u32>(this_ + 60, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u32);
    env.set_fix::<u32>(this_ + 56, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 44, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (98 as u8);
    env.set_fix::<u8>(this_ + 4, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(this_ + 52, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (0 as u32);
    env.set_fix::<u32>(this_ + 48, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
