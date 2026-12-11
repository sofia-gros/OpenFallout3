pub fn g00bb5120_fn_0(env: &mut Env, first: u32, last: u32, dest: u32) -> i32 {
    let mut count: i32 = 0;
    let mut result: u32 = 0;
    let mut src: u32 = 0;
    let mut dst: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (result as i32);
    __pc = 0;
    }
    2 => {
    __pc = if (src != first) { 5 } else { 1 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t1 = env.ptr_add(dst, (-((56 as i64))));
    dst = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = env.ptr_add(src, (-((56 as i64))));
    src = __t2;
    __pc = 4;
    }
    6 => {
    dst = dest;
    __pc = 5;
    }
    7 => {
    __pc = if (first != src) { 6 } else { 1 };
    }
    8 => {
    src = last;
    __pc = 7;
    }
    9 => {
    result = env.ptr_add(dest, (-((((count as i32) * (56 as i32)) as i64))));
    __pc = 8;
    }
    10 => {
    count = (((((env.ptr_key(last) - env.ptr_key(first)) / 1) as i32) as i32) / (56 as i32));
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return 0;
}
