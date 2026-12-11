pub fn g00619420_fn_0(env: &mut Env) -> u32 {
    let mut state: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((state != PTR_NULL) && (env.fix::<u8>(state + 0) != 0)) { env.fix::<u32>(state + 372) } else { (0 as u32) });
    __pc = 0;
    }
    2 => {
    state = (env.gptr(1) as u32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
