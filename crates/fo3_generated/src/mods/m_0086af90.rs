pub fn g0086af90_m_ReleaseShader_0(env: &mut Env, this_: u32) -> () {
    let mut pShader: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((({ let __v = env.fix::<i32>(((pShader + 4) as u32)) - 1; env.set_fix::<i32>(((pShader + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    __pc = if (pShader != PTR_NULL) { 3 } else { 0 };
    }
    5 => {
    pShader = env.fix::<u32>(this_ + 16);
    __pc = 4;
    }
    6 => {
    __pc = if (!env.fix::<bool>(this_ + 20)) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0086af90_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
