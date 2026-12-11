pub fn g00c5ede0_m_GetEntryAt_0(env: &mut Env, this_: u32, aiIndex: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.fix::<u32>((env.ptr_add((this_ as u32), (16 as i64)) as u32)) + ((aiIndex as u32) * 4));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
