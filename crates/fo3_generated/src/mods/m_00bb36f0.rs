pub fn g00bb36f0_m_FUN_00bb36f0_0(env: &mut Env, this_: u32) -> i32 {
    let mut p: u32 = 0;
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
    return (env.fix::<u16>((env.ptr_add((p as u32), (12 as i64)) as u32)) as i32);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (132 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
