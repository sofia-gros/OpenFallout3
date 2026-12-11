pub fn g00432e30_m_FUN_00432e30_0(env: &mut Env, this_: u32, uiMask: u32) -> bool {
    let mut bSet: bool = false;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return bSet;
    __pc = 1;
    }
    3 => {
    bSet = ((((env.fix::<u32>(env.fix::<u32>(this_ + 92) + 16) as u32) & (uiMask as u32)) as u32) != (0 as u32));
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 92) != PTR_NULL) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
