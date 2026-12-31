use super::{read, Status};
use std::collections::BTreeSet;

#[test]
fn stress_corpus() {
    let mut cases = BTreeSet::new();
    let mut failures = vec![];
    for line in include_str!("stress.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [group, case, oracle, text] = fields[..] else {
            panic!("{line}")
        };
        assert!(cases.insert((group, case)));
        let f = read(text);
        assert_eq!(f, read(text), "{case}");
        if oracle == "Unsupported" {
            assert_eq!(
                f.status,
                Status::Unsupported,
                "review newly supported case {case}"
            );
            continue;
        }
        if f.status != Status::Parsed {
            failures.push(format!("{case}: {:?}", f.status));
            continue;
        }
        for check in oracle.split('|') {
            let (symbol, phrase) = check.split_once('=').unwrap();
            if !f
                .nodes
                .iter()
                .any(|n| n.label == symbol && n.span.slice(text) == phrase)
            {
                failures.push(format!("{case}: missing {check}"));
            }
        }
    }
    assert_eq!(cases.len(), 20);
    assert!(failures.is_empty(), "{failures:#?}");
}
