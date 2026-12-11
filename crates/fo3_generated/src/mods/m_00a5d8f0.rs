pub fn g00a5d8f0_m_DecRefCount_1(env: &mut Env, this_: u32) -> () {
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

pub fn g00a5d8f0_fn_0(env: &mut Env, node: u32, arg1: i32, pkChild: u32) -> () {
    let mut spRetainedObject: u32 = 0;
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
    __pc = if (spRetainedObject != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    spRetainedObject = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00a5d8f0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a5d8f0_vdisp_3(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
