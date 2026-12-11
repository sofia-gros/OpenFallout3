pub fn g00a48ac0_m_GetKeyRange_0(env: &mut Env, this_: u32, outLo: u32, outHi: u32) -> () {
    let mut p: u32 = 0;
    let mut count: u32 = 0;
    let mut type_: i32 = 0;
    let mut stride: u8 = 0;
    let mut base: u32 = 0;
    let mut fKey: f32 = 0.0;
    let mut lo: f32 = 0.0;
    let mut hi: f32 = 0.0;
    let mut pucStride: u32 = 0;
    let mut pk: u32 = 0;
    let mut iTrack: i32 = 0;
    let mut key: u32 = 0;
    let mut iKeyCount: i32 = 0;
    let mut ucKeyStride: u8 = 0;
    let mut __pc: u32 = 34;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(outHi, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(outLo, __t2);
    __pc = 1;
    }
    3 => {
    return;
    __pc = 2;
    }
    4 => {
    let __t3 = env.fix::<f32>((env.ptr_add((base as u32), (((((count as u32) - (1 as u32)) as u32) * (stride as u32)) as i64)) as u32));
    env.set_fix::<f32>(outHi, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = env.fix::<f32>(base + 0);
    env.set_fix::<f32>(outLo, __t4);
    __pc = 4;
    }
    6 => {
    return;
    __pc = 5;
    }
    7 => {
    let __t5 = hi;
    env.set_fix::<f32>(outHi, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = lo;
    env.set_fix::<f32>(outLo, __t6);
    __pc = 7;
    }
    9 => {
    iTrack = ((iTrack) - 1);
    __pc = if (((iTrack) - 1) != 0) { 20 } else { 8 };
    }
    10 => {
    let __t7 = pucStride;
    pucStride = env.ptr_add(__t7, 1);
    __pc = 9;
    }
    11 => {
    let __t8 = pk;
    pk = env.ptr_add(__t8, 4);
    __pc = 10;
    }
    12 => {
    let __t9 = fKey;
    hi = __t9;
    __pc = 11;
    }
    13 => {
    __pc = if ((fKey as f64) > (hi as f64)) { 12 } else { 11 };
    }
    14 => {
    let __t10 = env.fix::<f32>((env.ptr_add((key as u32), (((((iKeyCount as i32) - (1 as i32)) as i32) * (ucKeyStride as i32)) as i64)) as u32));
    fKey = __t10;
    __pc = 13;
    }
    15 => {
    let __t11 = fKey;
    lo = __t11;
    __pc = 14;
    }
    16 => {
    __pc = if ((fKey as f64) < (lo as f64)) { 15 } else { 14 };
    }
    17 => {
    ucKeyStride = env.fix::<u8>(pucStride);
    __pc = 16;
    }
    18 => {
    iKeyCount = env.fix::<i32>((env.ptr_add((pk as u32), (-((28 as i64)))) as u32));
    __pc = 17;
    }
    19 => {
    let __t12 = env.fix::<f32>(key + ((0 as u32) * 4));
    fKey = __t12;
    __pc = 18;
    }
    20 => {
    key = env.fix::<u32>(pk);
    __pc = 19;
    }
    21 => {
    iTrack = 3;
    __pc = 20;
    }
    22 => {
    pk = (base + 48);
    __pc = 21;
    }
    23 => {
    pucStride = (base + 44);
    __pc = 22;
    }
    24 => {
    hi = env.g::<f32>(13);
    __pc = 23;
    }
    25 => {
    lo = env.g::<f32>(12);
    __pc = 24;
    }
    26 => {
    __pc = 25;
    }
    27 => {
    __pc = if ((type_ as i32) == (4 as i32)) { 26 } else { 5 };
    }
    28 => {
    __pc = if ((count as u32) > (0 as u32)) { 27 } else { 2 };
    }
    29 => {
    base = env.fix::<u32>(p + 12);
    __pc = 28;
    }
    30 => {
    stride = env.fix::<u8>(p + 20);
    __pc = 29;
    }
    31 => {
    type_ = env.fix::<i32>(p + 16);
    __pc = 30;
    }
    32 => {
    count = env.fix::<u32>(p + 8);
    __pc = 31;
    }
    33 => {
    __pc = if (p != PTR_NULL) { 32 } else { 2 };
    }
    34 => {
    p = env.fix::<u32>(this_ + 28);
    __pc = 33;
    }
    _ => { break; }
    }
    }
}
