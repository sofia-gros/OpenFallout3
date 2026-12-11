pub fn g00baab10_fn_1(env: &mut Env, first: u32, mut last: u32, mut dest: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return dest;
    __pc = 0;
    }
    2 => {
    __pc = if (first != last) { 3 } else { 1 };
    }
    3 => {
    dest = env.ptr_add(dest, -108);
    last = env.ptr_add(last, -108);
    env.copy_bytes(env.ptr_add(dest, -108), env.ptr_add(last, -108), 108);
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00baab10_fn_0(env: &mut Env, first: u32, last: u32, dest: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 3;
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
    result = env.ptr_add(dest, (-(((((((env.ptr_key(last) - env.ptr_key(first)) / 108) as i32) as i64)) * 108))));
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
