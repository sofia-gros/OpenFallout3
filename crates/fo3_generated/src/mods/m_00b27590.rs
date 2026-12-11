pub fn g00b27590_m_GetShaderParticleCount_0(env: &mut Env, this_: u32) -> u32 {
    let mut count: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return count;
    __pc = 0;
    }
    2 => {
    let __t1 = count;
    env.set_g::<u32>(6, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((26 as i32) + ((if ((env.g::<i32>(7) as i32) < (2 as i32)) { 0 } else { 52 }) as i32)) as u32);
    count = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if ((count as u32) == (0 as u32)) { 3 } else { 1 };
    }
    5 => {
    count = env.g::<u32>(6);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
