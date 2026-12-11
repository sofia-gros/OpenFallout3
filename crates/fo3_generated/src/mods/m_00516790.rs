pub fn g00516790_fn_0(env: &mut Env, source: u32, destination: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(source);
    env.set_fix::<i32>(destination, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
