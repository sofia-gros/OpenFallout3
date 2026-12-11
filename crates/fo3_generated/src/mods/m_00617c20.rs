pub fn g00617c20_m_FUN_00617c20_0(env: &mut Env, this_: u32, index: u32) -> bool {
    let mut entry: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(entry + 16) != 0) && env.fix::<bool>(entry + 8)) { 2 } else { 1 };
    }
    4 => {
    entry = (env.obj_base(95, 0) + ((index as u32) * 84));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
