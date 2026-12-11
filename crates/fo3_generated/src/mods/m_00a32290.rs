pub fn g00a32290_m_FUN_00a32290_0(env: &mut Env, this_: u32, afValue1: f32, afValue2: f32, afValue3: f32) -> () {
    let mut uiIndex: u32 = 0;
    let mut pElem: u32 = 0;
    let mut pNode: u32 = 0;
    let mut ucSlotIndex: u8 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    uiIndex = ((uiIndex) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((uiIndex as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 15 } else { 0 };
    }
    3 => {
    let __t1 = afValue3;
    env.set_fix::<f32>(pNode + 32, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = env.g::<f32>(0);
    env.set_fix::<f32>(pNode + 44, __t2);
    __pc = 1;
    }
    5 => {
    let __t3 = env.g::<f32>(0);
    env.set_fix::<f32>(pNode + 40, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = env.g::<f32>(0);
    env.set_fix::<f32>(pNode + 36, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (((env.fix::<u8>(pNode + 12) as i32) | (4 as i32)) as u8);
    env.set_fix::<u8>(pNode + 12, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = afValue2;
    env.set_fix::<f32>((env.fix::<u32>(pNode + 20) + ((ucSlotIndex as u32) * 24)) + 16, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = afValue1;
    env.set_fix::<f32>((env.fix::<u32>(pNode + 20) + ((ucSlotIndex as u32) * 24)) + 4, __t7);
    __pc = 8;
    }
    10 => {
    let __t8 = afValue3;
    env.set_fix::<f32>((env.fix::<u32>(pNode + 20) + ((ucSlotIndex as u32) * 24)) + 20, __t8);
    __pc = 9;
    }
    11 => {
    __pc = if (((env.fix::<u8>(pNode + 14) as i32) == (1 as i32)) && ((ucSlotIndex as u8) == (env.fix::<u8>(pNode + 15) as u8))) { 3 } else { 10 };
    }
    12 => {
    ucSlotIndex = env.fix::<u8>(pElem + 12);
    __pc = 11;
    }
    13 => {
    __pc = if (pNode != 0) { 12 } else { 1 };
    }
    14 => {
    pNode = env.fix::<u32>(pElem + 8);
    __pc = 13;
    }
    15 => {
    pElem = (env.fix::<u32>(this_ + 20) + ((uiIndex as u32) * 16));
    __pc = 14;
    }
    16 => {
    uiIndex = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
