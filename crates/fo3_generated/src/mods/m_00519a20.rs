pub fn g00519a20_m_FUN_00519a20_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 7;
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
    __pc = 1;
    }
    3 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 528, __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 520, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (0 as u8);
    env.set_fix::<u8>(this_ + 516, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 524, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(this_ + 512, __t5);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
