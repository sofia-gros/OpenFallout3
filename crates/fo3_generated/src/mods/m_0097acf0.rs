pub fn g0097acf0_m_GetElementAt_0(env: &mut Env, this_: u32, index: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((((((env.fix::<i32>((env.ptr_add((this_ as u32), (8 as i64)) as u32)) as i32) + (((index as i32) << ((4) as u32)) as i32)) as i32) + (4 as i32)) as u32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
