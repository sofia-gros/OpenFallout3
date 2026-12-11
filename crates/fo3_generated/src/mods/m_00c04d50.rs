pub fn g00c04d50_m_CopyByteAndStoreInt_0(env: &mut Env, this_: u32, aiValue: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = aiValue;
    env.set_fix::<i32>((env.ptr_add((this_ as u32), (92 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u8>((env.ptr_add((this_ as u32), (88 as i64)) as u32));
    env.set_fix::<u8>((env.ptr_add((this_ as u32), (5 as i64)) as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
