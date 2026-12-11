pub fn g00cfdb50_fn_0(env: &mut Env, apRange: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((((env.fix::<i32>(apRange + 0) as i32) + (env.fix::<i32>(env.fix::<u32>(apRange + 4) + ((((env.fix::<i32>(apRange + 8) as i32) - (1 as i32)) as u32) * 4)) as i32)) as i32) - (128 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
