pub fn g0046db30_m_release_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (!(({ let __v = env.fix::<i32>(((this_ + 4) as u32)) - 1; env.set_fix::<i32>(((this_ + 4) as u32), __v); __v }) != 0)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0046db30_m_clear_1(env: &mut Env, this_: u32) -> () {
    let mut old: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (old != PTR_NULL) { 2 } else { 0 };
    }
    4 => {
    old = env.fix::<u32>(this_ + 0);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0046db30_m_FUN_0046db30_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 3;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g0046db30_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
