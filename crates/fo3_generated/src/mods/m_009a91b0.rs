pub fn g009a91b0_fn_0(env: &mut Env, pList: i32, pOldEntry: i32, pNewEntry: i32, usValue: u16) -> () {
    let mut iVar1: i32 = 0;
    let mut pCached: i32 = 0;
    let mut pCur: i32 = 0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = usValue;
    env.set_fix::<u16>((((iVar1 as i32) + (18 as i32)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = pNewEntry;
    env.set_fix::<i32>((((iVar1 as i32) + (20 as i32)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((pCur as i32) != (pOldEntry as i32)) { 5 } else { 2 };
    }
    4 => {
    let __t3 = env.fix::<i32>((((pCur as i32) + (20 as i32)) as u32));
    pCur = __t3;
    __pc = 3;
    }
    5 => {
    let __t4 = pCur;
    iVar1 = __t4;
    __pc = 4;
    }
    6 => {
    pCur = env.fix::<i32>((((iVar1 as i32) + (20 as i32)) as u32));
    __pc = 3;
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    let __t5 = usValue;
    env.set_fix::<u16>((((pCached as i32) + (16 as i32)) as u32), __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = pNewEntry;
    env.set_fix::<i32>((((pCached as i32) + (12 as i32)) as u32), __t6);
    __pc = 8;
    }
    10 => {
    __pc = if ((pCached as i32) != (0 as i32)) { 9 } else { 7 };
    }
    11 => {
    let __t7 = pNewEntry;
    env.set_fix::<i32>((((pList as i32) + (16 as i32)) as u32), __t7);
    __pc = 10;
    }
    12 => {
    __pc = if ((iVar1 as i32) == (pOldEntry as i32)) { 11 } else { 6 };
    }
    13 => {
    return;
    __pc = 12;
    }
    14 => {
    let __t8 = usValue;
    env.set_fix::<u16>((((pCached as i32) + (16 as i32)) as u32), __t8);
    __pc = 13;
    }
    15 => {
    let __t9 = pNewEntry;
    env.set_fix::<i32>((((pCached as i32) + (12 as i32)) as u32), __t9);
    __pc = 14;
    }
    16 => {
    __pc = if ((pCached as i32) != (0 as i32)) { 15 } else { 13 };
    }
    17 => {
    __pc = if ((iVar1 as i32) == (0 as i32)) { 16 } else { 12 };
    }
    18 => {
    pCached = env.fix::<i32>((((pList as i32) + (40 as i32)) as u32));
    __pc = 17;
    }
    19 => {
    iVar1 = env.fix::<i32>((((pList as i32) + (16 as i32)) as u32));
    __pc = 18;
    }
    _ => { break; }
    }
    }
}
