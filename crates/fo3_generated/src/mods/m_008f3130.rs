pub fn g008f3130_m_FUN_008f3130_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(this_ + 20, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 40, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 10;
    env.set_fix::<i32>(this_ + 32, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 1.0f32;
    env.set_fix::<f32>(this_ + 28, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<u16>(this_ + 12) as i32) & (254 as i32)) as u16);
    env.set_fix::<u16>(this_ + 12, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0.0f32;
    env.set_fix::<f32>(this_ + 24, __t7);
    __pc = 6;
    }
    8 => {
    env.set_g::<i32>(21, ((env.g::<i32>(21)) + 1));
    __pc = 7;
    }
    9 => {
    let __t8 = (env.obj_base(51, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t8);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
