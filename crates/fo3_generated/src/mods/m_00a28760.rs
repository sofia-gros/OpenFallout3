pub fn g00a28760_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<i32>(62);
    env.set_g::<i32>(62, ((__t1) + 1));
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
