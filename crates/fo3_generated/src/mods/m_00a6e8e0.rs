pub fn g00a6e8e0_fn_0(env: &mut Env, object: u32, palette: u32) -> () {
    let mut children: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u16>(children + 166) as u32)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    i = (0 as u32);
    __pc = 2;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    __pc = if (children == 0) { 5 } else { 4 };
    }
    7 => {
    children = g00a6e8e0_vdisp_1(env, object);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<i32>(object + 8) as i32) != (0 as i32)) { 8 } else { 7 };
    }
    10 => {
    return;
    __pc = 9;
    }
    11 => {
    __pc = if (palette == 0) { 10 } else { 9 };
    }
    12 => {
    return;
    __pc = 11;
    }
    13 => {
    __pc = if (object == 0) { 12 } else { 11 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a6e8e0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00a6e8e0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
