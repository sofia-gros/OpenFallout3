pub fn g00a413d0_m_FindPairIndex_0(env: &mut Env, this_: u32, key0: u32, key1: u32) -> i32 {
    let mut result: i32 = 0;
    let mut i: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 8;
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
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 10) as u32)) { 6 } else { 1 };
    }
    4 => {
    let __t1 = (i as i32);
    result = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if (((env.fix::<u32>(item + 0) as u32) == (key0 as u32)) && ((env.fix::<u32>(item + 4) as u32) == (key1 as u32))) { 4 } else { 2 };
    }
    6 => {
    item = env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    i = (0 as u32);
    __pc = 3;
    }
    8 => {
    result = (-1);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
