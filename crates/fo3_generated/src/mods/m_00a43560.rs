pub fn g00a43560_m_FUN_00a43560_0(env: &mut Env, this_: u32, arg: i16) -> i32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>((env.ptr_add((env.fix::<u32>(this_ + 32) as u32), (8 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 32) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = if ((arg as i32) == (0 as i32)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
