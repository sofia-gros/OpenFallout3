pub fn g00d01000_fn_0(env: &mut Env) -> () {
    let mut s: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = s;
    env.set_g::<f32>(37, __t1);
    __pc = 0;
    }
    2 => {
    s = ((env.g::<f64>(36)).sqrt() as f32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
