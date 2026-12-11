pub fn g00981ac0_fn_0(env: &mut Env, result: u32, left: u32, right: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(left + 72) + 0) + 192) as u32) < (env.fix::<u32>(env.fix::<u32>(env.fix::<u32>(right + 72) + 0) + 192) as u32));
    env.set_fix::<bool>(result, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
