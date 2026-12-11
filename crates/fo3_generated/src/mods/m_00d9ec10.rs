pub fn g00d9ec10_m_SwapThreeInts_0(env: &mut Env, this_: u32, paiValues: u32) -> () {
    let mut b: u32 = 0;
    let mut t: i32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = t;
    env.set_fix::<i32>((paiValues + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(paiValues + ((2 as u32) * 4));
    env.set_fix::<i32>((b + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<i32>(b + ((2 as u32) * 4));
    t = __t3;
    __pc = 2;
    }
    4 => {
    let __t4 = t;
    env.set_fix::<i32>((paiValues + ((1 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>(paiValues + ((1 as u32) * 4));
    env.set_fix::<i32>((b + ((1 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>(b + ((1 as u32) * 4));
    t = __t6;
    __pc = 5;
    }
    7 => {
    let __t7 = t;
    env.set_fix::<i32>((paiValues + ((0 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<i32>(paiValues + ((0 as u32) * 4));
    env.set_fix::<i32>((b + ((0 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<i32>(b + ((0 as u32) * 4));
    t = __t9;
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    b = (this_ as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
