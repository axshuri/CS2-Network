use crate::route::Route;
pub fn routes(a: &Route, b: &Route) -> Vec<String> {
    let mut changes = vec![];
    if a.ip != b.ip {
        changes.push("Different destination addresses".into())
    }
    if a.config.mode != b.config.mode {
        changes.push("Different protocols or modes. RTTs measure different operations.".into())
    }
    for i in 0..a.hops.len().max(b.hops.len()) {
        match (a.hops.get(i), b.hops.get(i)) {
            (Some(x), Some(y)) if x.ttl == y.ttl => {
                let (left, right) = (x.addresses(), y.addresses());
                if left.is_empty() || right.is_empty() {
                    changes.push(format!("TTL {} · insufficient replies", x.ttl))
                } else if left != right {
                    changes.push(format!("TTL {} · {left:?} → {right:?}", x.ttl))
                }
                if let (Some(s), Some(t)) = (x.stats(), y.stats()) {
                    changes.push(format!(
                        "TTL {} · mean Δ {:+.2} ms · nonresponse Δ {:+.1} pp",
                        x.ttl,
                        t.avg - s.avg,
                        y.missing() - x.missing()
                    ))
                }
            }
            _ => changes.push(format!("Row {} · no matching TTL measured", i + 1)),
        }
    }
    changes
}
