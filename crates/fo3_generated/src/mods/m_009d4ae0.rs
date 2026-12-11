pub fn g009d4ae0_m_FUN_009d4ae0_0(env: &mut Env, this_: u32, x: i32, y: i32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<f32>(env.fix::<u32>(this_ + 96) + ((((((env.fix::<i32>(this_ + 16) as i32) * (y as i32)) as i32) + (x as i32)) as u32) * 4));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
