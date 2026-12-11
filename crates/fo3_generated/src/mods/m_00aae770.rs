pub fn g00aae770_fn_0(env: &mut Env, unused: u32, slot: u32) -> () {
    let mut value: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(slot, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((({ let __v = env.fix::<i32>(((value + 4) as u32)) - 1; env.set_fix::<i32>(((value + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    __pc = if (value != PTR_NULL) { 3 } else { 0 };
    }
    5 => {
    value = env.fix::<u32>(slot);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00aae770_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
