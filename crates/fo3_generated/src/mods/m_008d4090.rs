pub fn g008d4090_m_FUN_008d4090_0(env: &mut Env, this_: u32) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.ptr_add((p as u32), (env.fix::<i8>(p + 16) as i64));
    __pc = 1;
    }
    3 => {
    __pc = if ((p != PTR_NULL) && ((env.fix::<i8>(p + 24) as i32) == (1 as i32))) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 128);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
