pub fn g00cdea00_m_FUN_00cdea00_0(env: &mut Env, this_: u32, param_2: i8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((((param_2 as i32) != (0 as i32)) as i32) * (56 as i32)) as i8);
    env.set_fix::<i8>(((this_ as u32) + ((278 as u32) * 1)), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
