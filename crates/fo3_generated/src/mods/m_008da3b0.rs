pub fn g008da3b0_fn_0(env: &mut Env, node: u32, flag: bool) -> () {
    let mut obj: u32 = 0;
    let mut attach: u32 = 0;
    let mut holder: u32 = 0;
    let mut k: u32 = 0;
    let mut items: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((k as u32) != (0 as u32)) { 4 } else { 0 };
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = ((k as u32) - (1 as u32));
    k = __t1;
    __pc = 2;
    }
    4 => {
    items = env.fix::<u32>(holder + 160);
    __pc = 3;
    }
    5 => {
    __pc = if ((k as u32) != (0 as u32)) { 4 } else { 0 };
    }
    6 => {
    k = (env.fix::<u16>(holder + 166) as u32);
    __pc = 5;
    }
    7 => {
    __pc = if (holder != 0) { 6 } else { 0 };
    }
    8 => {
    holder = g008da3b0_vdisp_1(env, node);
    __pc = 7;
    }
    9 => {
    __pc = if flag { 8 } else { 0 };
    }
    10 => {
    let __t2 = (((env.fix::<u16>(attach + 12) as i32) | (64 as i32)) as u16);
    env.set_fix::<u16>(attach + 12, __t2);
    __pc = 9;
    }
    11 => {
    __pc = if (attach != 0) { 10 } else { 9 };
    }
    12 => {
    attach = g008da3b0_vdisp_2(env, obj);
    __pc = 11;
    }
    13 => {
    __pc = if (obj != 0) { 12 } else { 9 };
    }
    14 => {
    obj = env.fix::<u32>(node + 28);
    __pc = 13;
    }
    15 => {
    return;
    __pc = 14;
    }
    16 => {
    __pc = if (node == 0) { 15 } else { 14 };
    }
    _ => { break; }
    }
    }
}

pub fn g008da3b0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g008da3b0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
