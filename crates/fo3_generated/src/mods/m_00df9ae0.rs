pub fn g00df9ae0_fn_0(env: &mut Env) -> f32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(360);
    __pc = 0;
    }
    2 => {
    let __t1 = ((((env.g::<i32>(358) as i32) * (3 as i32)) as i32) << ((((env.g::<i32>(359) as i32) & (31 as i32))) as u32));
    env.set_g::<i32>(358, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
