pub fn g0061aed0_fn_0(env: &mut Env) -> () {
    let mut state: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((!(env.fix::<u8>(state + 328) != 0))) as u8);
    env.set_fix::<u8>(state + 328, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((state != PTR_NULL) && (env.fix::<u8>(state + 0) != 0)) { 1 } else { 0 };
    }
    3 => {
    state = (env.gptr(1) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
