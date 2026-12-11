pub fn g0046c840_m_FUN_0046c840_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 44, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    p = env.fix::<u32>(this_ + 44);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 44) != PTR_NULL) { 4 } else { 0 };
    }
    6 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 40, __t2);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    p = env.fix::<u32>(this_ + 40);
    __pc = 8;
    }
    10 => {
    __pc = if (env.fix::<u32>(this_ + 40) != PTR_NULL) { 9 } else { 5 };
    }
    11 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 36, __t3);
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = if ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 12 } else { 11 };
    }
    14 => {
    p = env.fix::<u32>(this_ + 36);
    __pc = 13;
    }
    15 => {
    __pc = if (env.fix::<u32>(this_ + 36) != PTR_NULL) { 14 } else { 10 };
    }
    _ => { break; }
    }
    }
}

pub fn g0046c840_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
