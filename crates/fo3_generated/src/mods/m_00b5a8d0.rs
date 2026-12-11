pub fn g00b5a8d0_m_MoveBefore_0(env: &mut Env, this_: u32, pNodeToMove: u32, pInsertBefore: u32) -> () {
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = pNodeToMove;
    env.set_fix::<u32>(pInsertBefore + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = pNodeToMove;
    env.set_fix::<u32>(env.fix::<u32>(pNodeToMove + 0) + 4, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(pNodeToMove + 0) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t3 = pInsertBefore;
    env.set_fix::<u32>(pNodeToMove + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<u32>(pInsertBefore + 0);
    env.set_fix::<u32>(pNodeToMove + 0, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = env.fix::<u32>(pNodeToMove + 0);
    env.set_fix::<u32>(env.fix::<u32>(pNodeToMove + 4) + 0, __t5);
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<u32>(pNodeToMove + 4) != PTR_NULL) { 6 } else { 5 };
    }
    8 => {
    let __t6 = env.fix::<u32>(pNodeToMove + 4);
    env.set_fix::<u32>(env.fix::<u32>(pNodeToMove + 0) + 4, __t6);
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(pNodeToMove + 0) != PTR_NULL) { 8 } else { 7 };
    }
    10 => {
    let __t7 = pNodeToMove;
    env.set_fix::<u32>(this_ + 4, __t7);
    __pc = 9;
    }
    11 => {
    __pc = if (env.fix::<u32>(this_ + 4) == pInsertBefore) { 10 } else { 9 };
    }
    12 => {
    let __t8 = env.fix::<u32>(pNodeToMove + 4);
    env.set_fix::<u32>(this_ + 4, __t8);
    __pc = 11;
    }
    13 => {
    __pc = if (env.fix::<u32>(this_ + 4) == pNodeToMove) { 12 } else { 11 };
    }
    14 => {
    let __t9 = env.fix::<u32>(pNodeToMove + 0);
    env.set_fix::<u32>(this_ + 0, __t9);
    __pc = 13;
    }
    15 => {
    __pc = if (env.fix::<u32>(this_ + 0) == pNodeToMove) { 14 } else { 13 };
    }
    16 => {
    __pc = if (pNodeToMove != pInsertBefore) { 15 } else { 0 };
    }
    _ => { break; }
    }
    }
}
