pub fn g005f1140_fn_0(env: &mut Env) -> bool {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = ((((env.g::<f32>(53) as f64) * (env.g::<f64>(57) as f64)) as f32)).cos();
    env.set_g::<f32>(56, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = ((((env.g::<f32>(52) as f64) * (env.g::<f64>(57) as f64)) as f32)).cos();
    env.set_g::<f32>(55, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = ((((env.g::<f32>(51) as f64) * (env.g::<f64>(57) as f64)) as f32)).cos();
    env.set_g::<f32>(54, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
