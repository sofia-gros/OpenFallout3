pub fn g00a53090_m_GetValueFromMember_0(env: &mut Env, this_: u32, apUnused: u32) -> i32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((env.ptr_add((p as u32), (12 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (!(p != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (16 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
