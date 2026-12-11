pub fn g00722c20_m_FUN_00722c20_0(env: &mut Env, this_: u32, value: i32) -> () {
    let mut node: u32 = 0;
    let mut count: i32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (node != 0) { 12 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(node + 0) != 0) { 3 } else { 2 };
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    __pc = if ((count as i32) == (0 as i32)) { 5 } else { 4 };
    }
    7 => {
    __pc = if (current != 0) { 10 } else { 6 };
    }
    8 => {
    let __t2 = env.fix::<u32>(current + 4);
    current = __t2;
    __pc = 7;
    }
    9 => {
    count = ((count) + 1);
    __pc = 8;
    }
    10 => {
    __pc = if (env.fix::<u32>(current + 0) != 0) { 9 } else { 8 };
    }
    11 => {
    current = node;
    __pc = 7;
    }
    12 => {
    count = 0;
    __pc = 11;
    }
    13 => {
    node = g00722c20_vdisp_2(env, (this_ + 140));
    __pc = 1;
    }
    14 => {
    return;
    __pc = 13;
    }
    15 => {
    __pc = if ((value as i32) == (0 as i32)) { 14 } else { 13 };
    }
    _ => { break; }
    }
    }
}

pub fn g00722c20_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00722c20_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
