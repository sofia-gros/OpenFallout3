pub fn g00def530_fn_0(env: &mut Env, value: f32, target: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(target + 4, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
