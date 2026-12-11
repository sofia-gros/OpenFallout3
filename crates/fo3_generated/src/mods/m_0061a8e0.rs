pub fn g0061a8e0_fn_0(env: &mut Env, value: u8) -> () {
    let mut state: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u8>((env.ptr_add((state as u32), (176 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    state = env.gptr(1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
