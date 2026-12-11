pub fn g00e493a0_m_FUN_00e493a0_0(env: &mut Env, this_: u32, pkStats: u32) -> () {
    let mut i: i32 = 0;
    let mut iSize: i32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_div(((env.fix::<i32>(pkStats + 0) as f32) as f64), env.r24((env.fix::<i32>(pkStats + 4)) as f64)) as f32);
    env.set_fix::<f32>(pkStats + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<i32>(pkStats + 4) as i32) + (env.fix::<i32>(env.fix::<u32>(this_ + 24) + 24) as i32));
    env.set_fix::<i32>(pkStats + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) < (env.fix::<i32>(env.fix::<u32>(this_ + 24) + 24) as i32)) { 7 } else { 2 };
    }
    5 => {
    let __t3 = (if ((env.fix::<i32>(pkStats + 12) as i32) > (iSize as i32)) { env.fix::<i32>(pkStats + 12) } else { iSize });
    env.set_fix::<i32>(pkStats + 12, __t3);
    __pc = 3;
    }
    6 => {
    let __t4 = ((env.fix::<i32>(pkStats + 0) as i32) + (iSize as i32));
    env.set_fix::<i32>(pkStats + 0, __t4);
    __pc = 5;
    }
    7 => {
    iSize = env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 24) + 8) + ((env.fix::<i32>(env.fix::<u32>(env.fix::<u32>(this_ + 24) + 20) + ((i as u32) * 4)) as u32) * 4));
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 4;
    }
    9 => {
    let __t6 = ((env.fix::<i32>(pkStats + 4) as i32) + (env.fix::<i32>(env.fix::<u32>(this_ + 24) + 36) as i32));
    env.set_fix::<i32>(pkStats + 4, __t6);
    __pc = 8;
    }
    10 => {
    let __t7 = ((env.fix::<i32>(pkStats + 0) as i32) + (env.fix::<i32>(env.fix::<u32>(this_ + 24) + 36) as i32));
    env.set_fix::<i32>(pkStats + 0, __t7);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
