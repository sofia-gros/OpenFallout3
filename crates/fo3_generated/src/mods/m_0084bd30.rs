pub fn g0084bd30_fn_0(env: &mut Env) -> () {
    let mut fAngleDifference: f32 = 0.0;
    let mut fStep: f64 = 0.0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (512 as u32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = (((fAngleDifference as f64) + (fStep as f64)) as f32);
    fAngleDifference = __t1;
    __pc = 1;
    }
    4 => {
    let __t2 = (fAngleDifference).cos();
    env.set_cell::<f32>(1, ((i as u32) * 4) as usize, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (fAngleDifference).sin();
    env.set_cell::<f32>(0, ((i as u32) * 4) as usize, __t3);
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    7 => {
    fStep = ((env.g::<f32>(2) as f64) * (env.g::<f64>(3) as f64));
    __pc = 6;
    }
    8 => {
    fAngleDifference = 0.0f32;
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
