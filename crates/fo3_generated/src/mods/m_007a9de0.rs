pub fn g007a9de0_m_FUN_007a9de0_0(env: &mut Env, this_: u32, node: u32, key: u32, out: u32) -> bool {
    let mut n: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(node, __t1);
    __pc = 1;
    }
    3 => {
    i = ((i) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as u32) < (2039 as u32)) { 7 } else { 2 };
    }
    5 => {
    return true;
    __pc = 3;
    }
    6 => {
    let __t2 = env.fix::<u32>((this_ + 0) + ((i as u32) * 4));
    env.set_fix::<u32>(node, __t2);
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<u32>((this_ + 0) + ((i as u32) * 4)) != PTR_NULL) { 6 } else { 3 };
    }
    8 => {
    i = ((((env.fix::<u32>(n + 28) as u32) % (2039 as u32 as u32)) as u32) + (1 as u32));
    __pc = 4;
    }
    9 => {
    return true;
    __pc = 8;
    }
    10 => {
    let __t3 = env.fix::<u32>(n + 32);
    env.set_fix::<u32>(node, __t3);
    __pc = 9;
    }
    11 => {
    __pc = if (env.fix::<u32>(n + 32) != PTR_NULL) { 10 } else { 8 };
    }
    12 => {
    let __t4 = n;
    env.set_fix::<u32>(out, __t4);
    __pc = 11;
    }
    13 => {
    let __t5 = env.fix::<u32>(n + 28);
    env.set_fix::<u32>(key, __t5);
    __pc = 12;
    }
    14 => {
    return false;
    __pc = 13;
    }
    15 => {
    __pc = if (!(n != PTR_NULL)) { 14 } else { 13 };
    }
    16 => {
    n = env.fix::<u32>(node);
    __pc = 15;
    }
    _ => { break; }
    }
    }
    return false;
}
