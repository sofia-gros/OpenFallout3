pub fn g00bea790_m_FUN_00bea790_0(env: &mut Env, this_: u32) -> u32 {
    let mut current: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return current;
    __pc = 0;
    }
    2 => {
    __pc = if (((current != PTR_NULL) && (env.fix::<u32>(current + 40) != PTR_NULL)) && (env.fix::<u32>(env.fix::<u32>(current + 40) + 40) != PTR_NULL)) { 3 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(current + 40);
    current = __t1;
    __pc = 2;
    }
    4 => {
    current = this_;
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
