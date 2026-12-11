pub fn g00432fe0_fn_0(env: &mut Env) -> () {
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_g::<f32>(249, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_g::<f32>(248, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = v;
    env.set_g::<f32>(247, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = v;
    env.set_g::<f32>(244, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = v;
    env.set_g::<f32>(243, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.g::<f32>(241);
    v = __t6;
    __pc = 5;
    }
    7 => {
    let __t7 = env.g::<f32>(242);
    env.set_g::<f32>(246, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.g::<f32>(240);
    env.set_g::<f32>(245, __t8);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
