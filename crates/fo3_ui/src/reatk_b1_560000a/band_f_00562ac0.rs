// Band F models: next seven functions of the <=250-line band.
// Hex addresses in comments are evidence anchors, not identifiers.

// 0x00562ac0: build "quest_topic" output name with length limits.
pub fn build_response_name(quest: Option<&str>, topic: Option<&str>, output: &mut String) {
    output.clear();
    let (quest, topic) = match (quest, topic) {
        (Some(q), Some(t)) => (q, t),
        _ => return,
    };
    let mut q = quest.to_string();
    let mut t = topic.to_string();
    if q.len() + t.len() > 25 {
        let quest_limit = 10usize;
        let mut topic_limit = 15usize;
        if q.len() > quest_limit {
            q.truncate(quest_limit);
        } else {
            topic_limit += quest_limit - q.len();
        }
        t.truncate(topic_limit);
    }
    *output = format!("{}_{}", q, t);
}
