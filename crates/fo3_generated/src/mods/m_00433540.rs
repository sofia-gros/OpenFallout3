pub fn g00433540_fn_1(env: &mut Env, list: u32, i: u32, mut item: u32) -> bool {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(list + 56) + ((i as u32) * 4));
    item = __t1;
    __pc = 1;
    }
    3 => {
    return false;
    __pc = 2;
    }
    4 => {
    __pc = if ((i as u32) >= (env.g::<i32>(101) as u32)) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00433540_m_FUN_00433540_0(env: &mut Env, this_: u32, value: u32) -> bool {
    let mut item: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 7;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if g00433540_fn_1(env, this_, i, item) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (item == value) { 4 } else { 2 };
    }
    6 => {
    i = (0 as u32);
    __pc = 3;
    }
    7 => {
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return false;
}
