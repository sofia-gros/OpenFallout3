pub fn g005e0650_fn_1(env: &mut Env, p: u32) -> () {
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
    __pc = if ((p != PTR_NULL) && ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32))) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g005e0650_m_GetSize_3(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>(this_ + 8);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005e0650_m__FUN_005e0650_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (g005e0650_m_GetSize_3(env, (this_ + 48)) as u32)) { 3 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g005e0650_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
