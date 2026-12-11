pub fn g00ad3b60_m_SetAppCulled_1(env: &mut Env, this_: u32, bCulled: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if bCulled { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g00ad3b60_m_GetAppCulled_2(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<u32>(this_ + 48) as u32) & (1 as u32)) != 0);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00ad3b60_fn_0(env: &mut Env, bCulled: bool) -> bool {
    let mut pkRoot: u32 = 0;
    let mut bWasCulled: bool = false;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return bWasCulled;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    bWasCulled = g00ad3b60_m_GetAppCulled_2(env, pkRoot);
    __pc = 2;
    }
    4 => {
    pkRoot = env.gptr(12);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
