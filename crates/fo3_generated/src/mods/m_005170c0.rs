pub fn g005170c0_fn_0(env: &mut Env, item: u32) -> bool {
    let mut found: bool = false;
    let mut e: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return found;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u32>(e + 4);
    e = __t2;
    __pc = 4;
    }
    4 => {
    __pc = if (e != 0) { 7 } else { 2 };
    }
    5 => {
    __pc = 2;
    }
    6 => {
    let __t1 = true;
    found = __t1;
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<u32>(e + 0) == item) { 6 } else { 3 };
    }
    8 => {
    e = (env.obj_base(55, 8) as u32);
    __pc = 4;
    }
    9 => {
    __pc = if (item != PTR_NULL) { 8 } else { 2 };
    }
    10 => {
    __pc = 9;
    }
    11 => {
    found = false;
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return false;
}
