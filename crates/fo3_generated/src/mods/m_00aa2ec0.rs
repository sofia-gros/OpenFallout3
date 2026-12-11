pub fn g00aa2ec0_fn_0(env: &mut Env, value: i64, destination: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i64>(destination, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
