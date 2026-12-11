pub fn g00519c90_fn_0(env: &mut Env, input: u32, offset: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((((env.fix::<i8>(input + ((env.fix::<u32>(offset) as u32) * 1)) as i32) == (9 as i32)) || ((env.fix::<i8>(input + ((env.fix::<u32>(offset) as u32) * 1)) as i32) == (32 as i32))) || ((env.fix::<i8>(input + ((env.fix::<u32>(offset) as u32) * 1)) as i32) == (44 as i32))) { 2 } else { 0 };
    }
    2 => {
    env.set_fix::<u32>(offset, ((env.fix::<u32>(offset)) + 1));
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
