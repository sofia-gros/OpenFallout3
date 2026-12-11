pub fn g008f2280_fn_0(env: &mut Env, a: i32) -> i32 {
    let mut node: u32 = 0;
    let mut all11: bool = false;
    let mut i: i32 = 0;
    let mut d: u32 = 0;
    let mut j: i32 = 0;
    let mut inst: u32 = 0;
    let mut skip: bool = false;
    let mut next: u32 = 0;
    let mut __pc: u32 = 27;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 26;
    }
    2 => {
    return (node as i32);
    __pc = 0;
    }
    3 => {
    j = ((j) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((j as i32) < (env.fix::<u16>(node + 156) as i32)) { 15 } else { 2 };
    }
    5 => {
    __pc = 1;
    }
    6 => {
    let __t1 = next;
    node = __t1;
    __pc = 5;
    }
    7 => {
    let __t2 = env.fix::<u32>(inst + 24);
    next = __t2;
    __pc = 6;
    }
    8 => {
    __pc = if (next == node) { 7 } else { 6 };
    }
    9 => {
    next = env.fix::<u32>(inst + 20);
    __pc = 8;
    }
    10 => {
    __pc = if (!skip) { 9 } else { 3 };
    }
    11 => {
    let __t3 = ((env.fix::<i8>(env.fix::<u32>(env.fix::<u32>(inst + 40) + 28) + ((env.fix::<u16>(env.fix::<u32>(inst + 12) + 28) as u32) * 1)) as i32) != (0 as i32));
    skip = __t3;
    __pc = 10;
    }
    12 => {
    __pc = if ((g008f2280_vdisp_1(env, env.fix::<u32>(inst + 12)) as i32) == (12 as i32)) { 11 } else { 10 };
    }
    13 => {
    skip = false;
    __pc = 12;
    }
    14 => {
    __pc = if ((g008f2280_vdisp_1(env, env.fix::<u32>(inst + 12)) as i32) != (11 as i32)) { 13 } else { 3 };
    }
    15 => {
    inst = env.fix::<u32>((env.fix::<u32>(node + 152) + ((j as u32) * 48)) + 0);
    __pc = 14;
    }
    16 => {
    j = 0;
    __pc = 4;
    }
    17 => {
    return (node as i32);
    __pc = 16;
    }
    18 => {
    __pc = if all11 { 17 } else { 16 };
    }
    19 => {
    i = ((i) + 1);
    __pc = 20;
    }
    20 => {
    __pc = if ((i as i32) < (env.fix::<u16>(node + 156) as i32)) { 24 } else { 18 };
    }
    21 => {
    let __t4 = ((g008f2280_vdisp_1(env, d) as i32) == (11 as i32));
    all11 = __t4;
    __pc = 19;
    }
    22 => {
    d = env.fix::<u32>(env.fix::<u32>((env.fix::<u32>(node + 152) + ((i as u32) * 48)) + 0) + 12);
    __pc = 21;
    }
    23 => {
    __pc = 18;
    }
    24 => {
    __pc = if (!all11) { 23 } else { 22 };
    }
    25 => {
    i = 0;
    __pc = 20;
    }
    26 => {
    all11 = true;
    __pc = 25;
    }
    27 => {
    node = (a as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g008f2280_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
