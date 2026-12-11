pub fn g00a45bc0_m_FUN_00a45bc0_0(env: &mut Env, this_: u32) -> () {
    let mut pChan: u32 = 0;
    let mut pData: u32 = 0;
    let mut iCount: i32 = 0;
    let mut s: u8 = 0;
    let mut iLast: i32 = 0;
    let mut __pc: u32 = 46;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32));
    env.set_fix::<f32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32)) as f64) > (env.fix::<f32>(this_ + 24) as f64)) { 1 } else { 0 };
    }
    3 => {
    iLast = ((iCount as i32) - (1 as i32));
    __pc = 2;
    }
    4 => {
    let __t2 = env.fix::<f32>(pData + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 20, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(pData + ((0 as u32) * 4)) as f64) < (env.fix::<f32>(this_ + 20) as f64)) { 4 } else { 3 };
    }
    6 => {
    __pc = if (pData != PTR_NULL) { 5 } else { 0 };
    }
    7 => {
    pData = env.fix::<u32>(pChan + 48);
    __pc = 6;
    }
    8 => {
    s = env.fix::<u8>(pChan + 75);
    __pc = 7;
    }
    9 => {
    iCount = env.fix::<i32>(pChan + 44);
    __pc = 8;
    }
    10 => {
    __pc = if (pChan != PTR_NULL) { 9 } else { 0 };
    }
    11 => {
    let __t3 = env.fix::<u32>(this_ + 72);
    pChan = __t3;
    __pc = 10;
    }
    12 => {
    let __t4 = env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32));
    env.set_fix::<f32>(this_ + 24, __t4);
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32)) as f64) > (env.fix::<f32>(this_ + 24) as f64)) { 12 } else { 11 };
    }
    14 => {
    iLast = ((iCount as i32) - (1 as i32));
    __pc = 13;
    }
    15 => {
    let __t5 = env.fix::<f32>(pData + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 20, __t5);
    __pc = 14;
    }
    16 => {
    __pc = if ((env.fix::<f32>(pData + ((0 as u32) * 4)) as f64) < (env.fix::<f32>(this_ + 20) as f64)) { 15 } else { 14 };
    }
    17 => {
    __pc = if (pData != PTR_NULL) { 16 } else { 11 };
    }
    18 => {
    s = env.fix::<u8>(pChan + 74);
    __pc = 17;
    }
    19 => {
    iCount = env.fix::<i32>(pChan + 32);
    __pc = 18;
    }
    20 => {
    pData = env.fix::<u32>(pChan + 36);
    __pc = 19;
    }
    21 => {
    __pc = if (pChan != PTR_NULL) { 20 } else { 11 };
    }
    22 => {
    let __t6 = env.fix::<u32>(this_ + 72);
    pChan = __t6;
    __pc = 21;
    }
    23 => {
    let __t7 = env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32));
    env.set_fix::<f32>(this_ + 24, __t7);
    __pc = 22;
    }
    24 => {
    __pc = if ((env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32)) as f64) > (env.fix::<f32>(this_ + 24) as f64)) { 23 } else { 22 };
    }
    25 => {
    iLast = ((iCount as i32) - (1 as i32));
    __pc = 24;
    }
    26 => {
    let __t8 = env.fix::<f32>(pData + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 20, __t8);
    __pc = 25;
    }
    27 => {
    __pc = if ((env.fix::<f32>(pData + ((0 as u32) * 4)) as f64) < (env.fix::<f32>(this_ + 20) as f64)) { 26 } else { 25 };
    }
    28 => {
    __pc = if (pData != PTR_NULL) { 27 } else { 22 };
    }
    29 => {
    s = env.fix::<u8>(pChan + 73);
    __pc = 28;
    }
    30 => {
    iCount = env.fix::<i32>(pChan + 20);
    __pc = 29;
    }
    31 => {
    pData = env.fix::<u32>(pChan + 24);
    __pc = 30;
    }
    32 => {
    __pc = if (pChan != PTR_NULL) { 31 } else { 22 };
    }
    33 => {
    let __t9 = env.fix::<u32>(this_ + 72);
    pChan = __t9;
    __pc = 32;
    }
    34 => {
    let __t10 = env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32));
    env.set_fix::<f32>(this_ + 24, __t10);
    __pc = 33;
    }
    35 => {
    __pc = if ((env.fix::<f32>((env.ptr_add((pData as u32), (((s as i32) * (iLast as i32)) as i64)) as u32)) as f64) > ((-3.4028234663852886e+38f64) as f64)) { 34 } else { 33 };
    }
    36 => {
    iLast = ((iCount as i32) - (1 as i32));
    __pc = 35;
    }
    37 => {
    let __t11 = env.fix::<f32>(pData + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 20, __t11);
    __pc = 36;
    }
    38 => {
    __pc = if ((env.fix::<f32>(pData + ((0 as u32) * 4)) as f64) < (3.4028234663852886e+38f64 as f64)) { 37 } else { 36 };
    }
    39 => {
    __pc = if (pData != PTR_NULL) { 38 } else { 33 };
    }
    40 => {
    s = env.fix::<u8>(pChan + 72);
    __pc = 39;
    }
    41 => {
    iCount = env.fix::<i32>(pChan + 8);
    __pc = 40;
    }
    42 => {
    pData = env.fix::<u32>(pChan + 12);
    __pc = 41;
    }
    43 => {
    __pc = if (pChan != PTR_NULL) { 42 } else { 33 };
    }
    44 => {
    pChan = env.fix::<u32>(this_ + 72);
    __pc = 43;
    }
    45 => {
    let __t12 = env.g::<f32>(7);
    env.set_fix::<f32>(this_ + 24, __t12);
    __pc = 44;
    }
    46 => {
    let __t13 = env.g::<f32>(6);
    env.set_fix::<f32>(this_ + 20, __t13);
    __pc = 45;
    }
    _ => { break; }
    }
    }
}
