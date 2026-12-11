pub fn g00734870_m_DecRefCount_1(env: &mut Env, this_: u32) -> () {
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
    __pc = if ((({ let __v = env.fix::<i32>(((this_ + 4) as u32)) - 1; env.set_fix::<i32>(((this_ + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00734870_m_FUN_00734870_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 1060, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 1060) != PTR_NULL) { 2 } else { 0 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 1060) != PTR_NULL) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00734870_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00734870_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
