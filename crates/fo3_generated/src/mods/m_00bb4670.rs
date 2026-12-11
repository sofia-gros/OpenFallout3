pub fn g00bb4670_m_FUN_00bb4670_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.ptr_key(env.fix::<u32>(this_ + 8)) - env.ptr_key(env.fix::<u32>(this_ + 4))) / 108) as i32) as u32);
    __pc = 0;
    }
    2 => {
    return (0 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if (!(env.fix::<u32>(this_ + 4) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
