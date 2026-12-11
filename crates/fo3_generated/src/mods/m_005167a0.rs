pub fn g005167a0_fn_0(env: &mut Env, output: u32, input: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(input);
    env.set_fix::<u32>(output, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
