pub fn g00cba0d0_fn_0(env: &mut Env, items: u32, count: u32) -> () {
    let mut i: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (count as u32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if ((p != 0) && ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32))) { 3 } else { 1 };
    }
    5 => {
    p = env.fix::<u32>(items + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00cba0d0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
