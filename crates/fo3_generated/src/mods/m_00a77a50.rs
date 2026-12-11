pub fn g00a77a50_fn_0(env: &mut Env, afX: f32, afY: f32, afZ: f32, afW: f32, apVec: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = afW;
    env.set_fix::<f32>(apVec + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = afZ;
    env.set_fix::<f32>(apVec + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = afY;
    env.set_fix::<f32>(apVec + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = afX;
    env.set_fix::<f32>(apVec + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
