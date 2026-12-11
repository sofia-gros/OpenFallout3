pub fn g005d1eb0_m_FUN_005d1eb0_0(env: &mut Env, this_: u32, slot: u16, mut value: u16, flag4: bool, flag5: bool) -> () {
    let mut shift: u32 = 0;
    let mut bits: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 12) as u32) | (bits as u32));
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = ((bits as u32) | (((((flag4 as i32) << ((shift) as u32)) as i32) | (((flag5 as i32) << ((((shift as u32) + (1 as u32))) as u32)) as i32)) as u32));
    bits = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = ((shift as u32) + (4 as u32));
    shift = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((value as i32) > (1 as i32)) { 4 } else { 2 };
    }
    6 => {
    bits = ((value as u32) << ((shift) as u32));
    __pc = 5;
    }
    7 => {
    __pc = if ((value as i32) > (0 as i32)) { 6 } else { 0 };
    }
    8 => {
    let __t4 = ((env.fix::<u32>(this_ + 12) as u32) & ((!((3 as u32) << ((shift) as u32))) as u32));
    env.set_fix::<u32>(this_ + 12, __t4);
    __pc = 7;
    }
    9 => {
    shift = (((((slot as i32) * (6 as i32)) as i32) + (16 as i32)) as u32);
    __pc = 8;
    }
    10 => {
    let __t5 = (15 as u16);
    value = __t5;
    __pc = 9;
    }
    11 => {
    __pc = if ((value as i32) > (15 as i32)) { 10 } else { 9 };
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    __pc = if ((slot as i32) == (2 as i32)) { 12 } else { 11 };
    }
    _ => { break; }
    }
    }
}
