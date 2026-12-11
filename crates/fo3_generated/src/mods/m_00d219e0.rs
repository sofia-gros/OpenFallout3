pub fn g00d219e0_m_SetLists_0(env: &mut Env, this_: u32, pFirstList: u32, pSecondList: u32) -> () {
    let mut pTail: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<i32>(pSecondList + 4);
    env.set_fix::<i32>(this_ + 20, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = pTail;
    env.set_fix::<u32>(this_ + 16, __t3);
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(pTail + 12) != PTR_NULL) { 5 } else { 3 };
    }
    5 => {
    let __t4 = env.fix::<u32>(pTail + 12);
    pTail = __t4;
    __pc = 4;
    }
    6 => {
    let __t5 = pSecondList;
    pTail = __t5;
    __pc = 4;
    }
    7 => {
    let __t6 = env.fix::<i32>(pFirstList + 4);
    env.set_fix::<i32>(this_ + 12, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = pTail;
    env.set_fix::<u32>(this_ + 8, __t7);
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(pTail + 12) != PTR_NULL) { 10 } else { 8 };
    }
    10 => {
    let __t8 = env.fix::<u32>(pTail + 12);
    pTail = __t8;
    __pc = 9;
    }
    11 => {
    pTail = pFirstList;
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
