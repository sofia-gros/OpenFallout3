pub fn g0074b5a0_fn_0(env: &mut Env, p0: u32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, p11: i32, p12: i32) -> bool {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0074b5a0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
