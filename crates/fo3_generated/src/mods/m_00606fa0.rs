pub fn g00606fa0_m_FUN_00606fa0_0(env: &mut Env, this_: u32) -> () {
    let mut ref_: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (!(({ let __v = env.fix::<i32>(((ref_ + 4) as u32)) - 1; env.set_fix::<i32>(((ref_ + 4) as u32), __v); __v }) != 0)) { 1 } else { 0 };
    }
    3 => {
    ref_ = (env.fix::<u32>(this_ + 0) + 20);
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00606fa0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
