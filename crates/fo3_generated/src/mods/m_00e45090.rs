pub fn g00e45090_m_FUN_00e45090_0(env: &mut Env, this_: u32, x: i32) -> () {
    let mut base: u32 = 0;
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
    base = (env.ptr_add((this_ as u32), (-((8 as i64)))) as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00e45090_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
