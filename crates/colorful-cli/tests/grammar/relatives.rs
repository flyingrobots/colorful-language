use super::{labels, read, tags, Forest, PosClass, Status, K};

fn family<const N: usize>(forest: &Forest, id: usize, symbols: [&str; N]) -> [usize; N] {
    forest.nodes[id]
        .alternatives
        .iter()
        .find(|path| path.iter().map(|&i| forest.nodes[i].label).eq(symbols))
        .unwrap_or_else(|| panic!("missing {symbols:?} under {:?}", forest.nodes[id]))
        .as_slice()
        .try_into()
        .unwrap()
}

fn split(f: &Forest, parent: usize, labels: [&str; 2], at: usize) -> [usize; 2] {
    f.nodes[parent]
        .alternatives
        .iter()
        .find(|path| {
            path.iter().map(|&i| f.nodes[i].label).eq(labels) && f.nodes[path[1]].span.start == at
        })
        .expect("connected reading at expected boundary")
        .as_slice()
        .try_into()
        .unwrap()
}

#[test]
fn buffalo_reading() {
    let s = "Buffalo buffalo Buffalo buffalo buffalo buffalo Buffalo buffalo.";
    let f = read(s);
    assert_eq!(f.status, Status::Parsed);
    let [compound] = family(&f, f.root.unwrap(), ["Compound"]);
    let [clause] = family(&f, compound, ["Clause"]);
    let [subject, vp] = split(&f, clause, ["Subject", "VP"], 40);
    let [np] = family(&f, subject, ["NP"]);
    let [head, relative] = split(&f, np, ["NP", "ObjectRelative"], 16);
    let [embedded, inner] = family(&f, relative, ["Subject", "transitive"]);
    let [agent] = family(&f, embedded, ["NP"]);
    let [outer, object] = family(&f, vp, ["verb", "Object"]);
    let [patient] = family(&f, object, ["NP"]);
    for (id, start) in [(head, 0), (agent, 16), (patient, 48)] {
        let [place, animal] = family(&f, id, ["name", "plural"]);
        assert_eq!(f.nodes[place].span.start, start);
        assert_eq!(f.nodes[place].span.slice(s), "Buffalo");
        assert_eq!(f.nodes[animal].span.slice(s), "buffalo");
    }
    assert_eq!(f.nodes[inner].span.start, 32);
    assert_eq!(f.nodes[outer].span.start, 40);
    assert_eq!(f, read(s));
}

#[test]
fn ordinary_relatives() {
    for s in ["The book I read arrived.", "The book that I read arrived."] {
        assert_eq!(labels(s, "ObjectRelative").len(), 1);
    }
    for s in [
        "London buses carry sheep.",
        "Chicago deer chase sheep.",
        "Paris aircraft carry deer.",
    ] {
        assert_eq!(read(s).status, Status::Parsed, "{s}");
        assert_eq!(tags(s)[1], PosClass::Open(K::Noun));
    }
    assert_eq!(
        labels(
            "London buses Paris drivers drive carry sheep.",
            "ObjectRelative"
        ),
        ["Paris drivers drive"]
    );
    for s in [
        "The book I read.",
        "The book I arrived fell.",
        "The book that I arrived arrived.",
    ] {
        assert_ne!(read(s).status, Status::Parsed, "{s}");
    }
}
