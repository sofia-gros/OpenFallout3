pub fn g005aeda0_fn_0(env: &mut Env, a1: u32) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.cell::<u16>(39, ((((20 as i32) * (env.fix::<u16>(a1) as i32)) as u32) * 2) as usize) as i32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (a1 != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    result = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
