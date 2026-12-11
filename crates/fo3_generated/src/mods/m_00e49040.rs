pub fn g00e49040_fn_0(env: &mut Env, pbResult: u32, bits: u32, bitIndex: u32) -> u32 {
    let mut wordIndex: u32 = 0;
    let mut bitWithinWord: u32 = 0;
    let mut mask: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return pbResult;
    __pc = 0;
    }
    2 => {
    let __t1 = ((((((env.fix::<i32>(bits + ((((((env.fix::<i32>(bits + ((0 as u32) * 4)) as u32) + (wordIndex as u32)) as u32) + (1 as u32)) as u32) * 4)) as u32) & (mask as u32)) as u32) != (0 as u32))) as u8);
    env.set_fix::<u8>(pbResult, __t1);
    __pc = 1;
    }
    3 => {
    mask = ((1 as u32) << ((bitWithinWord) as u32));
    __pc = 2;
    }
    4 => {
    bitWithinWord = ((bitIndex as u32) % (31 as u32));
    __pc = 3;
    }
    5 => {
    wordIndex = ((bitIndex as u32) / (31 as u32));
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
