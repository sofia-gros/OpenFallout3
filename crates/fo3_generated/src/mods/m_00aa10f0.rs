pub fn g00aa10f0_fn_0(env: &mut Env, pv: u32) -> () {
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
    __pc = if (pv != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00aa10f0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
