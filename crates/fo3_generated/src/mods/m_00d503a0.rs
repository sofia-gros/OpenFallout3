pub fn g00d503a0_m_FUN_00d503a0_0(env: &mut Env, this_: u32, arg0: i32, paiOut: u32) -> () {
    let mut v: i32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((v as i32) * (8 as i32));
    env.set_fix::<i32>((paiOut + ((0 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_fix::<i32>((paiOut + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    v = env.fix::<i32>((env.ptr_add((this_ as u32), (32 as i64)) as u32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
