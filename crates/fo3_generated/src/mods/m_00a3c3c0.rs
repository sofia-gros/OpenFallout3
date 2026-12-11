pub fn g00a3c3c0_fn_0(env: &mut Env, thisPtr: u32, arg1: i32, arg2: u16) -> i32 {
    let mut pData: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((env.ptr_add((pData as u32), (16 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (!(pData != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    pData = env.fix::<u32>((env.ptr_add((thisPtr as u32), (16 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
