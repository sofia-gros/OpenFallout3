pub fn g0094cda0_fn_0(env: &mut Env, scale: f32, dst: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(dst + 0) as i32) << ((env.fix::<i32>(dst + 8)) as u32));
    env.set_fix::<i32>(dst + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
