pub fn g00b71ad0_m_CopySourceData_0(env: &mut Env, this_: u32, src: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as i8);
    env.set_fix::<i8>(((this_ as u32) + ((520 as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as i8);
    env.set_fix::<i8>(((this_ as u32) + ((520 as u32) * 1)), __t2);
    __pc = 0;
    }
    4 => {
    __pc = if (src != PTR_NULL) { 2 } else { 3 };
    }
    _ => { break; }
    }
    }
}
