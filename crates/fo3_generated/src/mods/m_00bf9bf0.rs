pub fn g00bf9bf0_m_FUN_00bf9bf0_0(env: &mut Env, this_: u32, index: i32, value: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(env.ptr_add((env.ptr_add((this_ as u32), (8836 as i64)) as u32), (((index as i64)) * 4))) as i32) + (((env.fix::<i32>((env.ptr_add((this_ as u32), (8832 as i64)) as u32)) as i32) * (value as i32)) as i32));
    env.set_fix::<i32>(env.ptr_add((env.ptr_add((this_ as u32), (8836 as i64)) as u32), (((index as i64)) * 4)), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
