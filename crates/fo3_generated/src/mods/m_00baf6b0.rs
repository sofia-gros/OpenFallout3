pub fn g00baf6b0_m_FUN_00baf6b0_0(env: &mut Env, this_: u32, from: u32, to: u32, dest: u32) -> u32 {
    let mut count: u32 = 0;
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
    __pc = if (count != 0) { 2 } else { 1 };
    }
    4 => {
    result = env.ptr_add(dest, (((count as i64)) * 2));
    __pc = 3;
    }
    5 => {
    count = ((((env.ptr_key(to) - env.ptr_key(from)) / 2) as i32) as u32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
