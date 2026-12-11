pub fn g00bfcfe0_m_FUN_00bfcfe0_0(env: &mut Env, this_: u32) -> u32 {
    let mut zero: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = (zero as u8);
    env.set_fix::<u8>(this_ + 28, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = zero;
    env.set_fix::<u32>(this_ + 24, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (1 as u8);
    env.set_fix::<u8>(this_ + 29, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (4 as u32);
    env.set_fix::<u32>(this_ + 36, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = zero;
    env.set_fix::<u32>(this_ + 20, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = zero;
    env.set_fix::<u32>(this_ + 16, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = zero;
    env.set_fix::<u32>(this_ + 4, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = zero;
    env.set_fix::<u32>(this_ + 12, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = zero;
    env.set_fix::<u32>(this_ + 8, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = (15378724 as u32);
    env.set_fix::<u32>(this_ + 0, __t10);
    __pc = 10;
    }
    12 => {
    zero = (0 as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
