pub fn g00e450b0_m_FUN_00e450b0_0(env: &mut Env, this_: u32, arg0: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u8>((env.ptr_add(this_, (12 as i64)) as u32)) as i32) | (2 as i32)) as u8);
    env.set_fix::<u8>((env.ptr_add(this_, (12 as i64)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
