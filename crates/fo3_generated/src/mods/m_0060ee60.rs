pub fn g0060ee60_m_FUN_0060ee60_0(env: &mut Env, this_: u32) -> u32 {
    let mut result: u32 = 0;
    let mut i: u32 = 0;
    let mut slot: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (20 as u32)) { 13 } else { 1 };
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(result + 44, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(result + 40, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = env.fix::<u32>(env.fix::<u32>(slot) + 44);
    env.set_fix::<u32>(slot, __t3);
    __pc = 6;
    }
    8 => {
    let __t4 = slot;
    env.set_fix::<u32>(env.fix::<u32>(env.fix::<u32>(slot) + 44) + 40, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(slot, __t5);
    __pc = 6;
    }
    10 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(slot) + 44) != 0) { 8 } else { 9 };
    }
    11 => {
    let __t6 = env.fix::<u32>(slot);
    result = __t6;
    __pc = 10;
    }
    12 => {
    __pc = if (env.fix::<u32>(slot) != 0) { 11 } else { 2 };
    }
    13 => {
    slot = ((this_ + 4) + ((i as u32) * 4));
    __pc = 12;
    }
    14 => {
    i = (0 as u32);
    __pc = 3;
    }
    15 => {
    result = (0 as u32);
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
