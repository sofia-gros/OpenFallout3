pub fn g004d43f0_m_FUN_004d43f0_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (4 as i32)) { 7 } else { 0 };
    }
    3 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(((this_ + 48) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    __pc = if (p != PTR_NULL) { 5 } else { 1 };
    }
    7 => {
    p = env.fix::<u32>((this_ + 48) + ((i as u32) * 4));
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g004d43f0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
