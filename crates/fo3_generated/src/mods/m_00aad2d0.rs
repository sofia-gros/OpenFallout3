pub fn g00aad2d0_m_FUN_00aad2d0_0(env: &mut Env, this_: u32) -> () {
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
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00aad2d0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    0
}
