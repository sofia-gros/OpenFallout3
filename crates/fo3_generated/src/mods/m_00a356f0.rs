pub fn g00a356f0_m_ClearSlotById_0(env: &mut Env, this_: u32, id: i16) -> () {
    let mut i: i32 = 0;
    let mut kSlot: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (env.fix::<u8>(this_ + 50) as i32)) { 7 } else { 0 };
    }
    3 => {
    return;
    __pc = 1;
    }
    4 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(kSlot + 1, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(kSlot + 0, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i16>(kSlot + 2) as i16) == (id as i16)) { 5 } else { 1 };
    }
    7 => {
    kSlot = ((this_ + 52) + ((i as u32) * 8));
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
