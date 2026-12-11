pub fn g006cd8b0_fn_0(env: &mut Env, form: u32, type57: u32, type65: u32) -> bool {
    let mut __pc: u32 = 8;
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
    return true;
    __pc = 1;
    }
    3 => {
    let __t1 = form;
    env.set_fix::<u32>(type57, __t1);
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<u8>(form + 4) as i32) == (57 as i32)) { 3 } else { 1 };
    }
    5 => {
    return true;
    __pc = 4;
    }
    6 => {
    let __t2 = form;
    env.set_fix::<u32>(type65, __t2);
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<u8>(form + 4) as i32) == (65 as i32)) { 6 } else { 4 };
    }
    8 => {
    __pc = if (form != PTR_NULL) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
