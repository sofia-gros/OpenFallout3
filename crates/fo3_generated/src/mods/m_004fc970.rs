pub fn g004fc970_m_FUN_004fc970_0(env: &mut Env, this_: u32) -> u32 {
    let mut n: i32 = 0;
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
    let __t1 = env.g::<f32>(48);
    env.set_g::<f32>(50, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<f32>(47);
    env.set_g::<f32>(49, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = ((env.g::<i32>(42) as i32) + (1 as i32));
    env.set_g::<i32>(42, __t3);
    __pc = 3;
    }
    5 => {
    let __t4: u32 = env.alloc(4);
    let __t5 = (__t4 as u32);
    env.set_gptr(46, __t5);
    __pc = 4;
    }
    6 => {
    __pc = if (!(env.gptr(46) != PTR_NULL)) { 5 } else { 4 };
    }
    7 => {
    let __t6: u32 = env.alloc(12);
    let __t7 = (__t6 as u32);
    env.set_gptr(45, __t7);
    __pc = 6;
    }
    8 => {
    __pc = if (!(env.gptr(45) != PTR_NULL)) { 7 } else { 6 };
    }
    9 => {
    n = ((((env.g::<i32>(43) as i32) << ((8) as u32)) as i32) / (env.g::<i32>(44) as i32));
    __pc = 8;
    }
    10 => {
    __pc = if ((env.g::<i32>(42) as i32) == (0 as i32)) { 9 } else { 4 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
