pub fn g00a8f620_fn_0(env: &mut Env) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_gptr(5, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((({ let __v = env.fix::<i32>(((env.gptr(5) + 4) as u32)) - 1; env.set_fix::<i32>(((env.gptr(5) + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    p = env.gptr(5);
    __pc = 3;
    }
    5 => {
    __pc = if (env.gptr(5) != 0) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a8f620_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
