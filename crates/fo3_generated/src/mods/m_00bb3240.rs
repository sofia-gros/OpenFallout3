pub fn g00bb3240_m_FUN_00bb3240_0(env: &mut Env, this_: u32) -> u32 {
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
    return (env.fix::<u16>((env.ptr_add((p as u32), (12 as i64)) as u32)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (260 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
