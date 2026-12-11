pub fn g00baf5d0_fn_0(env: &mut Env, first: u32, last: u32, dest: u32) -> u32 {
    let mut off: i32 = 0;
    let mut result: u32 = 0;
    let mut __pc: u32 = 5;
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
    __pc = 1;
    }
    3 => {
    __pc = if ((off as i32) > (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    result = env.ptr_add(dest, (-((((off as i64)) * 2))));
    __pc = 3;
    }
    5 => {
    off = (((env.ptr_key(last) - env.ptr_key(first)) / 2) as i32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
