pub fn g00607340_m_FUN_00607340_0(env: &mut Env, this_: u32) -> () {
    let mut o: u32 = 0;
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
    __pc = if ((o != PTR_NULL) && ((({ let __v = env.fix::<i32>(((o + 4) as u32)) - 1; env.set_fix::<i32>(((o + 4) as u32), __v); __v }) as i32) == (0 as i32))) { 1 } else { 0 };
    }
    3 => {
    o = env.fix::<u32>(this_ + 4);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00607340_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
