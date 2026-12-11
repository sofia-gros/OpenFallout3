pub fn g004782c0_fn_0(env: &mut Env, param_1: u32) -> bool {
    let mut node: u32 = 0;
    let mut children: u32 = 0;
    let mut index: u32 = 0;
    let mut child: u32 = 0;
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
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as u32) < (env.fix::<u16>(children + 166) as u32)) { 6 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if g004782c0_fn_0(env, child) { 4 } else { 2 };
    }
    6 => {
    child = env.fix::<u32>(env.fix::<u32>(children + 160) + ((index as u32) * 4));
    __pc = 5;
    }
    7 => {
    index = (0 as u32);
    __pc = 3;
    }
    8 => {
    __pc = if (children != 0) { 7 } else { 1 };
    }
    9 => {
    children = g004782c0_vdisp_1(env, (param_1 as u32));
    __pc = 8;
    }
    10 => {
    __pc = if (node != 0) { 13 } else { 9 };
    }
    11 => {
    let __t1 = (env.fix::<i32>(node + 4) as u32);
    node = __t1;
    __pc = 10;
    }
    12 => {
    return true;
    __pc = 11;
    }
    13 => {
    __pc = if (node == (env.obj_base(16, 8) as u32)) { 12 } else { 11 };
    }
    14 => {
    node = g004782c0_vdisp_2(env, (param_1 as u32));
    __pc = 10;
    }
    15 => {
    return false;
    __pc = 14;
    }
    16 => {
    __pc = if (param_1 == 0) { 15 } else { 14 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g004782c0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g004782c0_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
