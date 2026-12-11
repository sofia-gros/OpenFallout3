pub fn g00cf5070_m_GetShapeAt_0(env: &mut Env, this_: u32, index: i32, buffer: u32) -> u32 {
    let mut shapes: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<u32>((env.ptr_add((shapes as u32), (((index as i32) << ((4) as u32)) as i64)) as u32));
    __pc = 0;
    }
    2 => {
    shapes = env.fix::<u32>((env.ptr_add((this_ as u32), (8 as i64)) as u32));
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
