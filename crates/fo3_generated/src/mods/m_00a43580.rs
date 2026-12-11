pub fn g00a43580_m_FUN_00a43580_0(env: &mut Env, this_: u32, flag: u16) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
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
    return env.fix::<u32>((env.ptr_add((p as u32), (16 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (32 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    __pc = if (!(flag != 0)) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
