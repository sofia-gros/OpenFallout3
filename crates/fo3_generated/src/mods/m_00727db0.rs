pub fn g00727db0_fn_0(env: &mut Env, x: f32, y: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = y;
    env.set_g::<f32>(149, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = x;
    env.set_g::<f32>(148, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
