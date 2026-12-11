pub fn g00ad57d0_fn_0(env: &mut Env, apLoadedRect: u32) -> () {
    let mut lhalfHeight: i32 = 0;
    let mut lhalfWidth: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (lhalfHeight as f32);
    env.set_g::<f32>(21, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (lhalfWidth as f32);
    env.set_g::<f32>(20, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add(env.r24((env.fix::<i32>(apLoadedRect + 12)) as f64), ((lhalfHeight as f32) as f64)) as f32);
    env.set_g::<f32>(19, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add(env.r24((env.fix::<i32>(apLoadedRect + 0)) as f64), ((lhalfWidth as f32) as f64)) as f32);
    env.set_g::<f32>(18, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (((((env.fix::<i32>(apLoadedRect + 4) as i32) - (env.fix::<i32>(apLoadedRect + 12) as i32)) as i32) / (2 as i32)) as i32);
    lhalfHeight = __t5;
    __pc = 4;
    }
    6 => {
    let __t6 = (((((env.fix::<i32>(apLoadedRect + 8) as i32) - (env.fix::<i32>(apLoadedRect + 0) as i32)) as i32) / (2 as i32)) as i32);
    lhalfWidth = __t6;
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
