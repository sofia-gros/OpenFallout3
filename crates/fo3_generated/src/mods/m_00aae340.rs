pub fn g00aae340_fn_3(env: &mut Env, children: u32, index: u32) -> u32 {
    let mut entry: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(entry);
    __pc = 0;
    }
    2 => {
    entry = (children + ((index as u32) * 4));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00aae340_m_FUN_00aae340_0(env: &mut Env, this_: u32, context: u32) -> () {
    let mut total: u32 = 0;
    let mut index: u32 = 0;
    let mut child: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as u32) < (total as u32)) { 6 } else { 1 };
    }
    4 => {
    __pc = 2;
    }
    5 => {
    __pc = if (child != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    child = g00aae340_fn_3(env, env.fix::<u32>(this_ + 160), index);
    __pc = 5;
    }
    7 => {
    index = (0 as u32);
    __pc = 3;
    }
    8 => {
    total = (env.fix::<u16>(this_ + 166) as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00aae340_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00aae340_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
