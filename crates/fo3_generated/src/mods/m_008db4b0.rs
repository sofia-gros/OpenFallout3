pub fn g008db4b0_m_FUN_008db4b0_0(env: &mut Env, this_: u32, i: i32, v: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (((((((i as i32) * (3 as i32)) as i32) + (27 as i32)) as i32) * (16 as i32)) as i64)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
