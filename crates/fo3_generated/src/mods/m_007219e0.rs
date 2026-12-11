pub fn g007219e0_m_FUN_007219e0_0(env: &mut Env, this_: u32, a: i32) -> () {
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
    __pc = if (o != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    o = env.fix::<u32>((env.ptr_add((this_ as u32), (-((32 as i64)))) as u32) + 0);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g007219e0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
