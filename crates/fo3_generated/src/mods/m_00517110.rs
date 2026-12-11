pub fn g00517110_fn_0(env: &mut Env, value: u32) -> bool {
    let mut found: bool = false;
    let mut node: u32 = 0;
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
    let __t2 = env.fix::<u32>(node + 4);
    node = __t2;
    __pc = 4;
    }
    4 => {
    __pc = if (node != PTR_NULL) { 7 } else { 2 };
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
    __pc = if (env.fix::<u32>(node + 0) == value) { 6 } else { 3 };
    }
    8 => {
    node = (env.obj_base(64, 8) as u32);
    __pc = 4;
    }
    9 => {
    __pc = if (value != PTR_NULL) { 8 } else { 2 };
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
