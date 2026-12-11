pub fn g00c04d80_m_SetByteValue_0(env: &mut Env, this_: u32, acValue: i8) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = acValue;
    env.set_fix::<i8>(env.ptr_add((this_ as u32), (88 as i64)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as i8);
    env.set_fix::<i8>(env.ptr_add((this_ as u32), (5 as i64)), __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((acValue as i8) != (env.fix::<i8>(env.ptr_add((this_ as u32), (88 as i64))) as i8)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}
