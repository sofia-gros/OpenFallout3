pub fn g004d3800_fn_0(env: &mut Env, firstX: f32, firstY: f32, secondX: f32, secondY: f32) -> f32 {
    let mut deltaX: f32 = 0.0;
    let mut deltaY: f32 = 0.0;
    let mut squared: f32 = 0.0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((squared as f64)).sqrt() as f32);
    __pc = 0;
    }
    2 => {
    squared = (env.x87_add((deltaX as f64), (deltaY as f64)) as f32);
    __pc = 1;
    }
    3 => {
    let __t1 = (env.x87_mul((deltaY as f64), (deltaY as f64)) as f32);
    deltaY = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = (env.x87_mul((deltaX as f64), (deltaX as f64)) as f32);
    deltaX = __t2;
    __pc = 3;
    }
    5 => {
    deltaY = (env.x87_sub((firstY as f64), (secondY as f64)) as f32);
    __pc = 4;
    }
    6 => {
    deltaX = (env.x87_sub((firstX as f64), (secondX as f64)) as f32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
