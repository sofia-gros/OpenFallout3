pub fn g00519c50_fn_0(env: &mut Env, str: u32, offset: u32) -> bool {
    let mut p: u32 = 0;
    let mut depth: i32 = 0;
    let mut __pc: u32 = 12;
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
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((depth as i32) != (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    __pc = if (env.fix::<i8>(p) != 0) { 10 } else { 3 };
    }
    5 => {
    p = env.ptr_add(p, 1);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    depth = ((depth) - 1);
    __pc = 6;
    }
    8 => {
    __pc = 5;
    }
    9 => {
    depth = ((depth) + 1);
    __pc = 8;
    }
    10 => {
    let __sw: i64 = ((env.fix::<i8>(p) as i64) as i64);
    __pc = if __sw == ((40 as i64) as i64) { 9 } else if __sw == ((41 as i64) as i64) { 7 } else { 5 };
    }
    11 => {
    depth = 0;
    __pc = 4;
    }
    12 => {
    p = env.ptr_add(str, (offset as i64));
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return false;
}
