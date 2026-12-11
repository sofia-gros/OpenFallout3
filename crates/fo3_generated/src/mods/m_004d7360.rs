pub fn g004d7360_fn_0(env: &mut Env) -> () {
    let mut current: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (current != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    current = (env.gptr(16) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g004d7360_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
