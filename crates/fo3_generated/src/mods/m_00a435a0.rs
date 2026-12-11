pub fn g00a435a0_m_FUN_00a435a0_0(env: &mut Env, this_: u32, arg1: i16) -> u32 {
    let mut obj: u32 = 0;
    let mut __pc: u32 = 6;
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
    return env.fix::<u32>((env.ptr_add((obj as u32), (12 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (obj != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    obj = env.fix::<u32>((env.ptr_add((this_ as u32), (32 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    return (0 as u32);
    __pc = 4;
    }
    6 => {
    __pc = if ((arg1 as i32) != (0 as i32)) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
