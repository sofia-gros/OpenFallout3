// 0x0057ebc0: celestial fade factor.
pub fn celestial_fade(time: f32, start: f32, end: f32, low: f32, high: f32) -> f32 {
    let begin = end - (end - start) * 0.5;
    let mid = low - (low - high) * 0.5;
    if time > high && mid > time {
        (mid - time) / (mid - high)
    } else if time >= mid && begin >= time {
        0.0
    } else if begin < time && time < end {
        (time - begin) / (end - begin)
    } else {
        1.0
    }
}
