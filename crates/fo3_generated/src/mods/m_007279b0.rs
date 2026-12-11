pub fn g007279b0_m_DecRefCount_1(env: &mut Env, this_: u32) -> () {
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

pub fn g007279b0_fn_0(env: &mut Env, object: u32) -> () {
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
    __pc = if (object != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g007279b0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
