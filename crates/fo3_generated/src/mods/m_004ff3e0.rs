pub fn g004ff3e0_m_FUN_004ff3e0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 8;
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
    let __t1 = 1.0f32;
    env.set_fix::<f32>(((this_ + 200) + ((5 as u32) * 4)), __t1);
    __pc = 2;
    }
    4 => {
    let __t2 = 1.0f32;
    env.set_fix::<f32>(((this_ + 200) + ((4 as u32) * 4)), __t2);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    let __t3 = 3;
    env.set_fix::<i32>(this_ + 752, __t3);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
