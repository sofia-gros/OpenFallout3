pub fn g00a92490_m_SetShortValue_0(env: &mut Env, this_: u32, value: i16) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i16>((env.fix::<u32>((env.ptr_add((this_ as u32), (72 as i64)) as u32)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<i16>((env.ptr_add((this_ as u32), (68 as i64)) as u32)) != 0) { 1 } else { 0 };
    }
    3 => {
    let __t2 = value;
    env.set_fix::<i16>((env.ptr_add((this_ as u32), (82 as i64)) as u32), __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
