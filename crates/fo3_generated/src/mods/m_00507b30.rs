pub fn g00507b30_m_FUN_00507b30_0(env: &mut Env, this_: u32, a: u32, b: u32, c: u32) -> u32 {
    let mut data: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(c, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(b, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(a, __t3);
    __pc = 3;
    }
    5 => {
    return env.fix::<u32>(data + 32);
    __pc = 4;
    }
    6 => {
    let __t4 = env.fix::<u8>(data + 28);
    env.set_fix::<u8>(c, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = env.fix::<u32>(data + 16);
    env.set_fix::<u32>(b, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (env.fix::<u16>(data + 8) as u32);
    env.set_fix::<u32>(a, __t6);
    __pc = 7;
    }
    9 => {
    __pc = if (data != PTR_NULL) { 8 } else { 4 };
    }
    10 => {
    data = env.fix::<u32>(this_ + 44);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
