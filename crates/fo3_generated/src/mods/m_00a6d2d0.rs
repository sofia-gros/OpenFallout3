pub fn g00a6d2d0_fn_2(env: &mut Env, mut pos: u32) -> u32 {
    let mut element: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return element;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(pos) + 0);
    pos = __t1;
    __pc = 1;
    }
    3 => {
    element = env.fix::<u32>(env.fix::<u32>(pos) + 8);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00a6d2d0_fn_0(env: &mut Env, obj: u32) -> () {
    let mut p: u32 = 0;
    let mut n: u32 = 0;
    let mut pListLink: u32 = 0;
    let mut next: u32 = 0;
    let mut item: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 33;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 23;
    }
    2 => {
    __pc = 17;
    }
    3 => {
    __pc = 10;
    }
    4 => {
    i = ((i) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((i as u32) < (env.fix::<u16>(obj + 166) as u32)) { 8 } else { 0 };
    }
    6 => {
    __pc = 4;
    }
    7 => {
    __pc = if (item != 0) { 6 } else { 4 };
    }
    8 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(obj + 160) + ((i as u32) * 4));
    item = __t1;
    __pc = 7;
    }
    9 => {
    i = (0 as u32);
    __pc = 5;
    }
    10 => {
    __pc = if ((g00a6d2d0_vdisp_1(env, obj) as u32) != (0 as u32)) { 9 } else { 0 };
    }
    11 => {
    __pc = if (pListLink != 0) { 14 } else { 3 };
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = if ((item != 0) && (env.fix::<u32>(item + 12) != 0)) { 12 } else { 11 };
    }
    14 => {
    let __t2 = g00a6d2d0_fn_2(env, pListLink);
    item = __t2;
    __pc = 13;
    }
    15 => {
    __pc = 3;
    }
    16 => {
    __pc = if (pListLink == 0) { 15 } else { 14 };
    }
    17 => {
    let __t3 = env.fix::<u32>(obj + 36);
    pListLink = __t3;
    __pc = 16;
    }
    18 => {
    __pc = 3;
    }
    19 => {
    __pc = 1;
    }
    20 => {
    __pc = if (n != 0) { 19 } else { 18 };
    }
    21 => {
    let __t4 = env.fix::<u32>(n + 4);
    n = __t4;
    __pc = 20;
    }
    22 => {
    __pc = 2;
    }
    23 => {
    __pc = if (n == (env.obj_base(6, 4) as u32)) { 22 } else { 21 };
    }
    24 => {
    __pc = 3;
    }
    25 => {
    __pc = if (n == 0) { 24 } else { 1 };
    }
    26 => {
    item = (0 as u32);
    __pc = 25;
    }
    27 => {
    next = (0 as u32);
    __pc = 26;
    }
    28 => {
    pListLink = (0 as u32);
    __pc = 27;
    }
    29 => {
    n = g00a6d2d0_vdisp_3(env, obj);
    __pc = 28;
    }
    30 => {
    __pc = if (p != 0) { 32 } else { 29 };
    }
    31 => {
    let __t5 = env.fix::<u32>(p + 48);
    p = __t5;
    __pc = 30;
    }
    32 => {
    __pc = 31;
    }
    33 => {
    p = env.fix::<u32>(obj + 12);
    __pc = 30;
    }
    _ => { break; }
    }
    }
}

pub fn g00a6d2d0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g00a6d2d0_vdisp_3(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00a6d2d0_vdisp_4(env: &mut Env, obj: u32, a0: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
