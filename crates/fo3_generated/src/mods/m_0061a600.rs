pub fn g0061a600_fn_0(env: &mut Env, value: u8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<u8>(env.ptr_add((env.gptr(1) as u32), (236 as i64)), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
