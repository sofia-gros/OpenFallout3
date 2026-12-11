pub fn g0078d080_m_FUN_0078d080_0(env: &mut Env, this_: u32, a: u32, b: u32) -> bool {
    let mut found: bool = false;
    let mut n: u32 = 0;
    let mut q: u32 = 0;
    let mut other: bool = false;
    let mut __pc: u32 = 35;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return found;
    __pc = 0;
    }
    2 => {
    let __t3 = env.fix::<u32>(n + 4);
    n = __t3;
    __pc = 3;
    }
    3 => {
    __pc = if (n != PTR_NULL) { 14 } else { 1 };
    }
    4 => {
    let __t2 = env.fix::<u32>(q + 4);
    q = __t2;
    __pc = 5;
    }
    5 => {
    __pc = if (q != PTR_NULL) { 8 } else { 2 };
    }
    6 => {
    __pc = 2;
    }
    7 => {
    let __t1 = true;
    other = __t1;
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u32>(q + 0) == a) { 7 } else { 4 };
    }
    9 => {
    q = env.fix::<u32>(env.fix::<u32>(n + 0) + 56);
    __pc = 5;
    }
    10 => {
    __pc = if (env.fix::<u32>(n + 0) != b) { 9 } else { 2 };
    }
    11 => {
    __pc = 1;
    }
    12 => {
    __pc = if other { 11 } else { 10 };
    }
    13 => {
    __pc = 1;
    }
    14 => {
    __pc = if ((!(env.fix::<u32>(n + 4) != PTR_NULL)) && (!(env.fix::<u32>(n + 0) != PTR_NULL))) { 13 } else { 12 };
    }
    15 => {
    n = env.fix::<u32>(this_ + 84);
    __pc = 3;
    }
    16 => {
    __pc = if (env.fix::<u32>(this_ + 84) != PTR_NULL) { 15 } else { 1 };
    }
    17 => {
    other = false;
    __pc = 16;
    }
    18 => {
    return found;
    __pc = 17;
    }
    19 => {
    __pc = if found { 18 } else { 17 };
    }
    20 => {
    let __t6 = env.fix::<u32>(n + 4);
    n = __t6;
    __pc = 21;
    }
    21 => {
    __pc = if (n != PTR_NULL) { 32 } else { 19 };
    }
    22 => {
    let __t5 = env.fix::<u32>(q + 4);
    q = __t5;
    __pc = 23;
    }
    23 => {
    __pc = if (q != PTR_NULL) { 26 } else { 20 };
    }
    24 => {
    __pc = 20;
    }
    25 => {
    let __t4 = true;
    found = __t4;
    __pc = 24;
    }
    26 => {
    __pc = if (env.fix::<u32>(q + 0) == a) { 25 } else { 22 };
    }
    27 => {
    q = env.fix::<u32>(env.fix::<u32>(n + 0) + 56);
    __pc = 23;
    }
    28 => {
    __pc = if (env.fix::<u32>(n + 0) != b) { 27 } else { 20 };
    }
    29 => {
    __pc = 19;
    }
    30 => {
    __pc = if found { 29 } else { 28 };
    }
    31 => {
    __pc = 19;
    }
    32 => {
    __pc = if ((!(env.fix::<u32>(n + 4) != PTR_NULL)) && (!(env.fix::<u32>(n + 0) != PTR_NULL))) { 31 } else { 30 };
    }
    33 => {
    n = env.fix::<u32>(this_ + 80);
    __pc = 21;
    }
    34 => {
    __pc = if (env.fix::<u32>(this_ + 80) != PTR_NULL) { 33 } else { 17 };
    }
    35 => {
    found = false;
    __pc = 34;
    }
    _ => { break; }
    }
    }
    return false;
}
