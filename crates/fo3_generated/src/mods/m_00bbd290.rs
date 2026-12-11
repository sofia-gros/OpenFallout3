pub fn g00bbd290_m_FUN_00bbd290_0(env: &mut Env, this_: u32, mut n: i32) -> u32 {
    let mut z: f32 = 0.0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = n;
    env.set_fix::<i32>(this_ + 20, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 5;
    n = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if ((n as i32) > (5 as i32)) { 3 } else { 2 };
    }
    5 => {
    let __t3 = z;
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = z;
    env.set_fix::<f32>(this_ + 4, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = z;
    env.set_fix::<f32>(this_ + 8, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = z;
    env.set_fix::<f32>(this_ + 12, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = z;
    env.set_fix::<f32>(this_ + 16, __t7);
    __pc = 8;
    }
    10 => {
    z = 0.0f32;
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
