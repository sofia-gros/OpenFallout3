pub fn g00998970_fn_0(env: &mut Env, ppA: u32, ppB: u32, pCtx: u32, pOutVal: u32, pOutFlag: u32) -> () {
    let mut pNodeA: u32 = 0;
    let mut pNodeB: u32 = 0;
    let mut pCtxLocal: u32 = 0;
    let mut pucBase: u32 = 0;
    let mut iIndexA: i32 = 0;
    let mut iIndexB: i32 = 0;
    let mut iIndex: i32 = 0;
    let mut iValue: i32 = 0;
    let mut bOk: i32 = 0;
    let mut nQ: i32 = 0;
    let mut nR: i32 = 0;
    let mut iResult: i32 = 0;
    let mut iIndexSwapped: i32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = iResult;
    env.set_fix::<i32>(pOutVal, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (if (env.fix::<i32>(pCtx + 16) != 0) { (env.fix::<u8>(pucBase + ((((4784 as i32) + (iIndexSwapped as i32)) as u32) * 1)) as i32) } else { (env.fix::<u8>(pucBase + ((((3760 as i32) + (iIndexSwapped as i32)) as u32) * 1)) as i32) });
    iResult = __t2;
    __pc = 1;
    }
    3 => {
    iIndexSwapped = ((((iIndexB as i32) * (32 as i32)) as i32) + (iIndexA as i32));
    __pc = 2;
    }
    4 => {
    __pc = if (bOk != 0) { 3 } else { 1 };
    }
    5 => {
    let __t3 = bOk;
    env.set_fix::<i32>(pOutFlag, __t3);
    __pc = 4;
    }
    6 => {
    iResult = iValue;
    __pc = 5;
    }
    7 => {
    let __t4 = ((((env.fix::<u8>((pucBase + ((((nR as i32) * (4 as i32)) as u32) * 1))) as i32) != (0 as i32))) as i32);
    bOk = __t4;
    __pc = 6;
    }
    8 => {
    let __t5 = ((nR as i32) * (5 as i32));
    nR = __t5;
    __pc = 7;
    }
    9 => {
    nR = ((nQ as i32) + (124 as i32));
    __pc = 8;
    }
    10 => {
    nQ = (env.fix::<u8>(pucBase + ((((((((iIndexA as i32) + (13 as i32)) as i32) * (32 as i32)) as i32) + (iIndexB as i32)) as u32) * 1)) as i32);
    __pc = 9;
    }
    11 => {
    __pc = if ((iValue as i32) == (1 as i32)) { 10 } else { 6 };
    }
    12 => {
    bOk = ((((env.fix::<i32>((env.ptr_add(env.ptr_add(pucBase, (5872 as i64)), (((iValue as i32) * (80 as i32)) as i64)) as u32)) as i32) == (2 as i32))) as i32);
    __pc = 11;
    }
    13 => {
    iValue = (if (env.fix::<i32>(pCtx + 16) != 0) { (env.fix::<u8>(pucBase + ((((4784 as i32) + (iIndex as i32)) as u32) * 1)) as i32) } else { (env.fix::<u8>(pucBase + ((((3760 as i32) + (iIndex as i32)) as u32) * 1)) as i32) });
    __pc = 12;
    }
    14 => {
    iIndex = ((((iIndexA as i32) * (32 as i32)) as i32) + (iIndexB as i32));
    __pc = 13;
    }
    15 => {
    iIndexB = env.fix::<i32>(pNodeB + 12);
    __pc = 14;
    }
    16 => {
    iIndexA = env.fix::<i32>(pNodeA + 12);
    __pc = 15;
    }
    17 => {
    pucBase = env.fix::<u32>(pCtxLocal + 0);
    __pc = 16;
    }
    18 => {
    pCtxLocal = pCtx;
    __pc = 17;
    }
    19 => {
    pNodeB = env.fix::<u32>(ppB);
    __pc = 18;
    }
    20 => {
    pNodeA = env.fix::<u32>(ppA);
    __pc = 19;
    }
    _ => { break; }
    }
    }
}
