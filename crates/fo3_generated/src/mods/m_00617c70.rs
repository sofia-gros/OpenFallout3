pub fn g00617c70_m_FUN_00617c70_0(env: &mut Env, this_: u32) -> () {
    let mut current: u32 = 0;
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
    __pc = if ((({ let __v = env.fix::<i32>(((current + 4) as u32)) - 1; env.set_fix::<i32>(((current + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    __pc = if (current != PTR_NULL) { 2 } else { 0 };
    }
    4 => {
    current = env.fix::<u32>(this_ + 24);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00617c70_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
