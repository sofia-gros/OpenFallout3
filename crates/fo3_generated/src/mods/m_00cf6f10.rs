pub fn g00cf6f10_fn_0(env: &mut Env, pRec: u32) -> i32 {
    let mut a: u32 = 0;
    let mut pFirstBase: u32 = 0;
    let mut pSecond: u32 = 0;
    let mut pSecondBase: u32 = 0;
    let mut y: u32 = 0;
    let mut b: u32 = 0;
    let mut pSecondBase2: u32 = 0;
    let mut pFirst2: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00cf6f10_vdisp_1(env, y, (env.ptr_add((pFirst2 as u32), (env.fix::<i8>(pFirst2 + 5) as i64)) as u32));
    __pc = 0;
    }
    2 => {
    pFirst2 = env.fix::<u32>(pRec + 0);
    __pc = 1;
    }
    3 => {
    y = (env.ptr_add((pSecondBase2 as u32), (env.fix::<i8>(pSecondBase2 + 16) as i64)) as u32);
    __pc = 2;
    }
    4 => {
    pSecondBase2 = (env.ptr_add((b as u32), (env.fix::<i8>(b + 5) as i64)) as u32);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<u8>(b + 4) as i32) == (3 as i32)) { 4 } else { 0 };
    }
    6 => {
    b = env.fix::<u32>(pRec + 4);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    y = (env.ptr_add((pFirstBase as u32), (env.fix::<i8>(pFirstBase + 16) as i64)) as u32);
    __pc = 7;
    }
    9 => {
    pSecondBase = (env.ptr_add((pSecond as u32), (env.fix::<i8>(pSecond + 5) as i64)) as u32);
    __pc = 8;
    }
    10 => {
    pSecond = env.fix::<u32>(pRec + 4);
    __pc = 9;
    }
    11 => {
    pFirstBase = (env.ptr_add((a as u32), (env.fix::<i8>(a + 5) as i64)) as u32);
    __pc = 10;
    }
    12 => {
    __pc = if ((env.fix::<u8>(a + 4) as i32) == (3 as i32)) { 11 } else { 6 };
    }
    13 => {
    __pc = if (((env.fix::<u8>(a + 4) as i32) == (3 as i32)) && ((env.fix::<u8>(env.fix::<u32>(pRec + 4) + 4) as i32) == (3 as i32))) { 0 } else { 12 };
    }
    14 => {
    a = env.fix::<u32>(pRec + 0);
    __pc = 13;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00cf6f10_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
