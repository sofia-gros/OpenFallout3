pub fn g00def540_fn_0(env: &mut Env, a: f32, b: f32, t: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<f32>(t + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<f32>(t + 0, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
