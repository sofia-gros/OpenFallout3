pub fn g00519af0_fn_0(env: &mut Env, opcode: u32) -> u32 {
    let mut result: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.obj_base(0, 0) + ((((opcode as u32) - (256 as u32)) as u32) * 40)) as u32);
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = ((env.obj_base(1, 0) + ((((opcode as u32) - (4096 as u32)) as u32) * 40)) as u32);
    result = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((((opcode as u32) - (4096 as u32)) as u32) <= (567 as u32)) { 3 } else { 1 };
    }
    5 => {
    __pc = if ((((opcode as u32) - (256 as u32)) as u32) <= (203 as u32)) { 2 } else { 4 };
    }
    6 => {
    result = (0 as u32);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
