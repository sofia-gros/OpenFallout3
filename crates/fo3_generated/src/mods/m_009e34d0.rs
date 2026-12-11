pub fn g009e34d0_m_FUN_009e34d0_0(env: &mut Env, this_: u32, k: i32) -> u32 {
    let mut index: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((((index as u32) + (12 as u32)) as u32));
    __pc = 0;
    }
    2 => {
    let __t1 = ((index as u32) + (env.fix::<u32>(this_ + 80) as u32));
    index = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((index as u32) << ((6) as u32));
    index = __t2;
    __pc = 2;
    }
    4 => {
    return env.fix::<u32>(this_ + 124);
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i32>(this_ + 84) as i32) == (1 as i32)) { 4 } else { 3 };
    }
    6 => {
    return env.fix::<u32>((((index as u32) + (12 as u32)) as u32));
    __pc = 0;
    }
    7 => {
    let __t3 = ((index as u32) + (env.fix::<u32>(this_ + 88) as u32));
    index = __t3;
    __pc = 6;
    }
    8 => {
    let __t4 = ((index as u32) << ((6) as u32));
    index = __t4;
    __pc = 7;
    }
    9 => {
    __pc = if (((((k as u32) as u32) & (2147483648 as u32)) as u32) == (0 as u32)) { 5 } else { 8 };
    }
    10 => {
    index = (((((k as u32) as u32) & (7 as u32 as u32)) as u32) >> ((((32 as u32) - (env.fix::<u32>(this_ + 24) as u32))) as u32));
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
