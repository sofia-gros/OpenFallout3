pub fn g00721690_m_FUN_00721690_0(env: &mut Env, this_: u32, first: u32, second: u32) -> () {
    let mut object: u32 = 0;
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
    __pc = if (object != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    object = env.fix::<u32>((env.ptr_add((this_ as u32), (-((128 as i64)))) as u32) + 96);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00721690_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
