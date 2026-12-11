pub fn g00cf6a80_fn_0(env: &mut Env) -> () {
    let mut root: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((1.000311017036438f64 as f64) / (root as f64)) as f32);
    env.set_g::<f32>(529, __t1);
    __pc = 0;
    }
    2 => {
    root = ((0.9590659737586975f64).sqrt() as f32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
