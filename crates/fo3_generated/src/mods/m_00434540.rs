pub fn g00434540_m_AcquireReference_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00434540_m_DecRef_2(env: &mut Env, this_: u32) -> () {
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

pub fn g00434540_fn_0(env: &mut Env, conv: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t1 = conv;
    env.set_gptr(5, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (env.gptr(5) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    __pc = if ((env.gptr(5) as u32) != p) { 5 } else { 0 };
    }
    7 => {
    p = (conv as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00434540_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
