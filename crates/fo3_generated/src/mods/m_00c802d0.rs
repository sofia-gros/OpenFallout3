pub fn g00c802d0_fn_0(env: &mut Env, p: u32) -> u32 {
    let mut r: u32 = 0;
    let mut i: u32 = 0;
    let mut child: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u16>(p + 166) as u32)) { 8 } else { 1 };
    }
    4 => {
    let __t1 = g00c802d0_fn_0(env, child);
    r = __t1;
    __pc = 2;
    }
    5 => {
    __pc = if (child != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    child = env.fix::<u32>(env.fix::<u32>(p + 160) + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    __pc = 1;
    }
    8 => {
    __pc = if (r != PTR_NULL) { 7 } else { 6 };
    }
    9 => {
    i = (0 as u32);
    __pc = 3;
    }
    10 => {
    __pc = if ((!(r != PTR_NULL)) && (g00c802d0_vdisp_1(env, p) != 0)) { 9 } else { 1 };
    }
    11 => {
    r = env.fix::<u32>(p + 28);
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00c802d0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
