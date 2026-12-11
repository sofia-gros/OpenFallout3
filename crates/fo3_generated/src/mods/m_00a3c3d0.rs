pub fn g00a3c3d0_fn_0(env: &mut Env, self_: u32, arg1: i32, arg2: u16) -> u8 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u8>((env.ptr_add(p, (20 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    return (0 as u8);
    __pc = 1;
    }
    3 => {
    __pc = if (!(p != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add((self_ as u32), (16 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
