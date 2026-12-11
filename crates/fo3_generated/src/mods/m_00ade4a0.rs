pub fn g00ade4a0_fn_0(env: &mut Env) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_to_i64((env.g::<f32>(31) as f64)) as u32);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
