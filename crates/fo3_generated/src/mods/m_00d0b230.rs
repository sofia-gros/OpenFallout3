pub fn g00d0b230_m_SetDstFields_0(env: &mut Env, this_: u32, a: u32) -> () {
    let mut pDst: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(this_ + 8);
    env.set_fix::<f32>(pDst + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(this_ + 8);
    env.set_fix::<f32>(pDst + 20, __t2);
    __pc = 1;
    }
    3 => {
    pDst = env.fix::<u32>(a + 8);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
