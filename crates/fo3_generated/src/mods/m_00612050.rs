pub fn g00612050_m_DecRef_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = this_;
    if __t1 != PTR_NULL {
    g00612050_vdisp_2(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    __pc = if (!(({ let __v = env.fix::<i32>(((this_ + 8) as u32)) - 1; env.set_fix::<i32>(((this_ + 8) as u32), __v); __v }) != 0)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00612050_m_FUN_00612050_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 5;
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
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 2 } else { 0 };
    }
    4 => {
    let __t2 = true;
    env.set_fix::<bool>(env.fix::<u32>(env.fix::<u32>(this_ + 68)) + 40, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = true;
    env.set_fix::<bool>(this_ + 72, __t3);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00612050_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
