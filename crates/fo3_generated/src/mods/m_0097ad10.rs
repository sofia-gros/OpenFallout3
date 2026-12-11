pub fn g0097ad10_m_SetChildShape_0(env: &mut Env, this_: u32, index: i32, shape: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = shape;
    env.set_fix::<u32>((env.ptr_add(env.ptr_add((env.fix::<i32>((env.ptr_add((this_ as u32), (24 as i64)) as u32)) as u32), (((index as i32) << ((4) as u32)) as i64)), (4 as i64)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
