pub fn g00a487f0_m_GetNestedPointer_0(env: &mut Env, this_: u32, apUnused: u32) -> u32 {
    let mut ptr: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((env.ptr_add((ptr as u32), (12 as i64)) as u32));
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (!(ptr != PTR_NULL)) { 2 } else { 1 };
    }
    4 => {
    ptr = env.fix::<u32>((env.ptr_add((this_ as u32), (28 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
