pub fn g00bb36d0_m_GetThirdElement_0(env: &mut Env, this_: u32) -> u32 {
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
    return env.fix::<u32>(p + ((2 as u32) * 4));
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
    return PTR_NULL;
}
