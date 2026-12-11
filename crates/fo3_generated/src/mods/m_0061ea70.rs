pub fn g0061ea70_fn_0(env: &mut Env) -> f32 {
    let mut first: f32 = 0.0;
    let mut second: f32 = 0.0;
    let mut denominator: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_div(env.r24((env.g::<i32>(107)) as f64), (denominator as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t1 = (((env.x87_div((second as f64), (first as f64)) as f64) * (env.g::<f64>(108) as f64)) as f32);
    denominator = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<f32>(109);
    denominator = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((second as f64) > (first as f64)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    second = (env.g::<i32>(62) as f32);
    __pc = 5;
    }
    7 => {
    first = (env.g::<i32>(63) as f32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
