pub fn g00a35fe0_m_FUN_00a35fe0_0(env: &mut Env, this_: u32, target: u32, id: u16, value: u32) -> u16 {
    let mut index: u16 = 0;
    let mut entry: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<u16>(2);
    __pc = 0;
    }
    2 => {
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as u16) < (env.fix::<u16>(this_ + 64) as u16)) { 10 } else { 1 };
    }
    4 => {
    return index;
    __pc = 2;
    }
    5 => {
    let __t1 = ((env.fix::<u32>(target + 48) as u32) | (128 as u32));
    env.set_fix::<u32>(target + 48, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (target as u32);
    env.set_fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 60) + ((index as u32) * 4)) + 4, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = id;
    env.set_fix::<u16>(env.fix::<u32>(env.fix::<u32>(this_ + 60) + ((index as u32) * 4)) + 0, __t3);
    __pc = 6;
    }
    8 => {
    let __t4 = value;
    env.set_fix::<u32>(env.fix::<u32>(env.fix::<u32>(this_ + 60) + ((index as u32) * 4)) + 8, __t4);
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(entry + 4) == 0) { 8 } else { 2 };
    }
    10 => {
    entry = env.fix::<u32>(env.fix::<u32>(this_ + 60) + ((index as u32) * 4));
    __pc = 9;
    }
    11 => {
    index = (0 as u16);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
