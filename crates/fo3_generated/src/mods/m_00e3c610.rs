pub fn g00e3c610_fn_0(env: &mut Env, out: u32, a1: i32, a2: i32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return out;
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u8);
    env.set_fix::<u8>(out, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
