pub fn g0061b960_fn_0(env: &mut Env) -> bool {
    let mut state: u32 = 0;
    let mut kind: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return (((kind as u32) == (2 as u32)) || ((kind as u32) == (3 as u32)));
    __pc = 1;
    }
    3 => {
    kind = env.fix::<u32>(state + 1212);
    __pc = 2;
    }
    4 => {
    __pc = if ((state != PTR_NULL) && (env.fix::<u8>(state + 0) != 0)) { 3 } else { 1 };
    }
    5 => {
    state = env.gptr(1);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
