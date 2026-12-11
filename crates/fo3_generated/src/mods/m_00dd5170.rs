pub fn g00dd5170_m_CopySixInts_0(env: &mut Env, this_: u32, pSource: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(pSource + ((5 as u32) * 4));
    env.set_fix::<i32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(pSource + ((4 as u32) * 4));
    env.set_fix::<i32>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>(pSource + ((3 as u32) * 4));
    env.set_fix::<i32>(this_ + 20, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(pSource + ((2 as u32) * 4));
    env.set_fix::<i32>(this_ + 16, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>(pSource + ((1 as u32) * 4));
    env.set_fix::<i32>(this_ + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>(pSource + ((0 as u32) * 4));
    env.set_fix::<i32>(this_ + 8, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
