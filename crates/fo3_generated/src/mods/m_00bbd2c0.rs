pub fn g00bbd2c0_m_FUN_00bbd2c0_0(env: &mut Env, this_: u32, x: f32, y: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 16, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>(this_ + 12, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>(this_ + 8, __t3);
    __pc = 0;
    }
    2 => {
    let __t4 = y;
    env.set_fix::<f32>(this_ + 4, __t4);
    __pc = 1;
    }
    3 => {
    let __t5 = 2;
    env.set_fix::<i32>(this_ + 20, __t5);
    __pc = 2;
    }
    4 => {
    let __t6 = x;
    env.set_fix::<f32>(this_ + 0, __t6);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
