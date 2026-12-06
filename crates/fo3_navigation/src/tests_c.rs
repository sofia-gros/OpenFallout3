//! measured_c のテスト (期待値は MAPPING 導出表からのみ)。
use fo3_navigation::measured_c::*;
#[test]
fn lod_task_cases() {
    let mut seen: Vec<(i32, i16, i16)> = vec![];
    let task = lod_task_new_006117e0(77, "World", 300, -2, 2, &mut |_a, _b, lod, x, y| { seen.push((lod, x, y)); "Data\\Meshes\\X".to_string() });
    assert_eq!(task.task_name, "Meshes\\X");
    assert_eq!(task.priority, 3); assert!(!task.loaded && !task.header_parsed && !task.fade_queued);
    assert_eq!(task.task_flag, 0); assert_eq!(task.block, 77);
    assert_eq!(seen, vec![(2, 300, -2)]);
}
