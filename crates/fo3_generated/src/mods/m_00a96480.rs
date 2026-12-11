pub fn g00a96480_m_FUN_00a96480_0(env: &mut Env, this_: u32, p: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = p;
    env.set_fix::<u32>((env.ptr_add((this_ as u32), (92 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
