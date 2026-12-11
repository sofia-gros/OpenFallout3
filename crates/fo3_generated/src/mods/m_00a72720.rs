pub fn g00a72720_m_FUN_00a72720_0(env: &mut Env, this_: u32, uiIndex: u32, ppcData: u32, ppvStream: u32, pusVertexCount: u32, piFormat: u32, piStride: u32, piUsage: u32) -> bool {
    let mut kRecord: u32 = 0;
    let mut pvStream: u32 = 0;
    let mut pkBuffer: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = env.ptr_add(env.fix::<u32>(pkBuffer + 8), (env.fix::<u32>(kRecord + 24) as i64));
    env.set_fix::<u32>(ppcData, __t1);
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if ((!(pkBuffer != PTR_NULL)) || ((env.fix::<u32>(pkBuffer + 4) as u32) < (env.fix::<u32>(kRecord + 24) as u32))) { 3 } else { 2 };
    }
    5 => {
    pkBuffer = env.fix::<u32>(env.fix::<u32>(this_ + 32) + ((env.fix::<u32>(kRecord + 20) as u32) * 4));
    __pc = 4;
    }
    6 => {
    return false;
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<u32>(kRecord + 20) as u32) > (env.fix::<u16>(this_ + 38) as u32)) { 6 } else { 5 };
    }
    8 => {
    let __t2 = env.fix::<i32>(kRecord + 16);
    env.set_fix::<i32>(piUsage, __t2);
    __pc = 7;
    }
    9 => {
    let __t3 = env.fix::<i32>(kRecord + 8);
    env.set_fix::<i32>(piStride, __t3);
    __pc = 8;
    }
    10 => {
    let __t4 = env.fix::<i32>(kRecord + 12);
    env.set_fix::<i32>(piFormat, __t4);
    __pc = 9;
    }
    11 => {
    let __t5 = env.fix::<u16>(this_ + 12);
    env.set_fix::<u16>(pusVertexCount, __t5);
    __pc = 10;
    }
    12 => {
    return false;
    __pc = 11;
    }
    13 => {
    __pc = if (!(pvStream != PTR_NULL)) { 12 } else { 11 };
    }
    14 => {
    let __t6 = pvStream;
    env.set_fix::<u32>(ppvStream, __t6);
    __pc = 13;
    }
    15 => {
    pvStream = env.fix::<u32>(kRecord + 4);
    __pc = 14;
    }
    16 => {
    kRecord = (env.fix::<u32>(this_ + 20) + ((uiIndex as u32) * 28));
    __pc = 15;
    }
    17 => {
    return false;
    __pc = 16;
    }
    18 => {
    __pc = if (!(env.fix::<u32>(this_ + 20) != PTR_NULL)) { 17 } else { 16 };
    }
    19 => {
    return false;
    __pc = 18;
    }
    20 => {
    __pc = if ((uiIndex as u32) >= (env.fix::<u32>(this_ + 16) as u32)) { 19 } else { 18 };
    }
    _ => { break; }
    }
    }
    return false;
}
