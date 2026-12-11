pub fn g00619ef0_fn_0(env: &mut Env) -> u32 {
    let mut state: u32 = 0;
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
    return env.fix::<u32>((env.ptr_add((state as u32), (196 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if ((state != PTR_NULL) && (env.fix::<u8>(state + 0) != 0)) { 2 } else { 1 };
    }
    4 => {
    state = env.gptr(1);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
