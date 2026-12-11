pub fn g009b2d90_fn_0(env: &mut Env, pData: u32) -> () {
    let mut bytes: u32 = 0;
    let mut flags: u32 = 0;
    let mut state: u8 = 0;
    let mut value: u8 = 0;
    let mut mask: u16 = 0;
    let mut mask8: u8 = 0;
    let mut __pc: u32 = 23;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u16>(flags) as i32) & (4093 as i32)) as u16);
    env.set_fix::<u16>(flags, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = mask8;
    env.set_fix::<u8>((bytes + ((13 as u32) * 1)), __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<u16>(flags) as i32) & (32 as i32)) as i32) != (0 as i32)) { 2 } else { 0 };
    }
    4 => {
    let __t3 = ((env.fix::<u16>(flags) as u16) & (mask as u16));
    env.set_fix::<u16>(flags, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (6 as u8);
    env.set_fix::<u8>((bytes + ((13 as u32) * 1)), __t4);
    __pc = 4;
    }
    6 => {
    mask = (4094 as u16);
    __pc = 5;
    }
    7 => {
    __pc = if ((((env.fix::<u16>(flags) as i32) & (16 as i32)) as i32) != (0 as i32)) { 6 } else { 3 };
    }
    8 => {
    let __t5 = ((env.fix::<u16>(flags) as u16) & (mask as u16));
    env.set_fix::<u16>(flags, __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = (4 as u8);
    env.set_fix::<u8>((bytes + ((13 as u32) * 1)), __t6);
    __pc = 8;
    }
    10 => {
    mask = (65527 as u16);
    __pc = 9;
    }
    11 => {
    __pc = if ((((env.fix::<u16>(flags) as i32) & (mask8 as i32)) as i32) != (0 as i32)) { 10 } else { 7 };
    }
    12 => {
    mask8 = (8 as u8);
    __pc = 11;
    }
    13 => {
    __pc = if (((state as i32) == (24 as i32)) || ((state as i32) == (1 as i32))) { 12 } else { 0 };
    }
    14 => {
    let __t7 = env.fix::<u8>(bytes + ((12 as u32) * 1));
    state = __t7;
    __pc = 13;
    }
    15 => {
    let __t8 = ((env.fix::<u16>(flags) as u16) | (mask as u16));
    env.set_fix::<u16>(flags, __t8);
    __pc = 14;
    }
    16 => {
    let __t9 = (0 as u8);
    env.set_fix::<u8>((bytes + ((13 as u32) * 1)), __t9);
    __pc = 15;
    }
    17 => {
    let __t10 = value;
    env.set_fix::<u8>((bytes + ((12 as u32) * 1)), __t10);
    __pc = 16;
    }
    18 => {
    mask = (1024 as u16);
    __pc = 17;
    }
    19 => {
    value = env.fix::<u8>(bytes + ((13 as u32) * 1));
    __pc = 18;
    }
    20 => {
    __pc = if ((env.fix::<u8>(bytes + ((12 as u32) * 1)) as i32) == (19 as i32)) { 19 } else { 14 };
    }
    21 => {
    __pc = 20;
    }
    22 => {
    flags = (env.ptr_add((pData as u32), (16 as i64)) as u32);
    __pc = 21;
    }
    23 => {
    bytes = (pData as u32);
    __pc = 22;
    }
    _ => { break; }
    }
    }
}
