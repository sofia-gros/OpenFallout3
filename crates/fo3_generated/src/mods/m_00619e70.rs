pub fn g00619e70_fn_0(env: &mut Env) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (env.ptr_add((p as u32), (376 as i64)) as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((p != PTR_NULL) && (env.fix::<u8>(p + 0) != 0)) { 2 } else { 1 };
    }
    4 => {
    p = env.gptr(209);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
