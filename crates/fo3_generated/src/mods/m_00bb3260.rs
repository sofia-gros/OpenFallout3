pub fn g00bb3260_m_FUN_00bb3260_0(env: &mut Env, this_: u32, apData: u32, ausValue: u16) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return p;
    __pc = 0;
    }
    2 => {
    let __t1 = ausValue;
    env.set_fix::<u16>((env.ptr_add((p as u32), (12 as i64)) as u32), __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = apData;
    env.set_fix::<u32>((env.ptr_add((p as u32), (8 as i64)) as u32), __t2);
    __pc = 2;
    }
    4 => {
    __pc = if (p != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (260 as i64)) as u32));
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
