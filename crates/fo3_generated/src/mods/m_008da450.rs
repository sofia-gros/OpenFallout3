pub fn g008da450_fn_0(env: &mut Env, node: u32) -> u32 {
    let mut extra: u32 = 0;
    let mut result: u32 = 0;
    let mut group: u32 = 0;
    let mut i: u32 = 0;
    let mut child: u32 = 0;
    let mut __pc: u32 = 15;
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
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u16>(group + 166) as u32)) { 7 } else { 1 };
    }
    4 => {
    __pc = 1;
    }
    5 => {
    __pc = if (result != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    let __t1 = g008da450_fn_0(env, child);
    result = __t1;
    __pc = 5;
    }
    7 => {
    child = env.fix::<u32>(env.fix::<u32>(group + 160) + ((i as u32) * 4));
    __pc = 6;
    }
    8 => {
    i = (0 as u32);
    __pc = 3;
    }
    9 => {
    __pc = if (group != PTR_NULL) { 8 } else { 1 };
    }
    10 => {
    group = g008da450_vdisp_1(env, node);
    __pc = 9;
    }
    11 => {
    __pc = if (!(result != PTR_NULL)) { 10 } else { 1 };
    }
    12 => {
    result = (if (extra != PTR_NULL) { g008da450_vdisp_2(env, extra) } else { (0 as u32) });
    __pc = 11;
    }
    13 => {
    extra = env.fix::<u32>(node + 28);
    __pc = 12;
    }
    14 => {
    return (0 as u32);
    __pc = 13;
    }
    15 => {
    __pc = if (!(node != PTR_NULL)) { 14 } else { 13 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008da450_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g008da450_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
