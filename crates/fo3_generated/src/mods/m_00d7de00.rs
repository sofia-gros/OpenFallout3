pub fn g00d7de00_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.g::<i32>(0) as i32) == (1 as i32));
    env.set_g::<bool>(1, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
