pub fn g00a435c0_m_FUN_00a435c0_0(env: &mut Env, this_: u32, arg: i16) -> i8 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as i8);
    __pc = 0;
    }
    2 => {
    return (env.fix::<u8>(env.ptr_add((p as u32), (20 as i64))) as i8);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 32);
    __pc = 3;
    }
    5 => {
    return (0 as i8);
    __pc = 4;
    }
    6 => {
    __pc = if ((arg as i32) != (0 as i32)) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
    return 0;
}
