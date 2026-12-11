pub fn g00900d70_m_FUN_00900d70_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(180);
    env.set_fix::<f32>(this_ + 200, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 211, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.g::<f32>(179);
    env.set_fix::<f32>(this_ + 196, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
