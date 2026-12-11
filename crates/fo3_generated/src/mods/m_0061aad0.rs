pub fn g0061aad0_fn_0(env: &mut Env) -> bool {
    let mut state: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<u32>(state + 1212) as u32) == (0 as u32));
    __pc = 0;
    }
    2 => {
    state = env.gptr(1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
