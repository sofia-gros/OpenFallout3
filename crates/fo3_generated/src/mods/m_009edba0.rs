pub fn g009edba0_fn_0(env: &mut Env, self_: u32) -> i32 {
    let mut container: u32 = 0;
    let mut total: i32 = 0;
    let mut index: i32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return total;
    __pc = 0;
    }
    2 => {
    index = ((index) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((index as i32) < (env.fix::<i32>(container + 72) as i32)) { 4 } else { 1 };
    }
    4 => {
    let __t1 = ((total as i32) + (g009edba0_vdisp_1(env, env.fix::<u32>(env.fix::<u32>(container + 68) + ((index as u32) * 4))) as i32));
    total = __t1;
    __pc = 2;
    }
    5 => {
    index = 0;
    __pc = 3;
    }
    6 => {
    total = 0;
    __pc = 5;
    }
    7 => {
    container = (self_ as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g009edba0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
