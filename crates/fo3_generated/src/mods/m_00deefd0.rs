pub fn g00deefd0_m_FUN_00deefd0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    let __t1 = 1.0f32;
    env.set_fix::<f32>(this_ + 116, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 112, __t2);
    __pc = 5;
    }
    7 => {
    let __t3 = (20 as u16);
    env.set_fix::<u16>(this_ + 64, __t3);
    __pc = 6;
    }
    8 => {
    let __t4 = (3 as u16);
    env.set_fix::<u16>(this_ + 16, __t4);
    __pc = 7;
    }
    9 => {
    let __t5 = env.obj_base(23, 4);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
