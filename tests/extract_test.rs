use codeskeleton::extract::extract_file;
use codeskeleton::languages::SupportedLanguage;
use codeskeleton::types::{EdgeKind, NodeKind};
use std::path::Path;

// Each file declares Scale and two functions. Only total calls a local function.
fn check_fixture(extension: &str, scale_kind: NodeKind, module: &str, helper: &str) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(format!("sample.{extension}"));
    let language = SupportedLanguage::from_extension(extension).unwrap();
    let graph = extract_file(&path, language).unwrap();
    assert_eq!(graph.nodes.len(), 4, "{extension}: {:?}", graph.nodes);
    assert_eq!(graph.edges.len(), 5, "{extension}: {:?}", graph.edges);

    let is_java = language == SupportedLanguage::Java;
    let (parent, kind, relation) = if is_java {
        ("sample_scale", NodeKind::Method, EdgeKind::HasMethod)
    } else {
        ("sample", NodeKind::Function, EdgeKind::Contains)
    };
    let callee = format!("{parent}_{helper}");
    let caller = format!("{parent}_total");
    for (id, expected) in [
        ("sample", NodeKind::File),
        ("sample_scale", scale_kind),
        (callee.as_str(), kind),
        (caller.as_str(), kind),
    ] {
        assert!(
            graph.nodes.iter().any(|n| n.id == id && n.kind == expected),
            "{extension}: missing {expected} {id}"
        );
    }

    for (from, edge, to) in [
        ("sample", EdgeKind::Imports, module),
        ("sample", EdgeKind::Contains, "sample_scale"),
        (parent, relation, callee.as_str()),
        (parent, relation, caller.as_str()),
        (caller.as_str(), EdgeKind::Calls, callee.as_str()),
    ] {
        assert!(
            graph
                .edges
                .iter()
                .any(|e| e.source == from && e.kind == edge && e.target == to),
            "{extension}: missing {from} -> {edge:?} -> {to}"
        );
    }
}

#[test]
fn python() {
    check_fixture("py", NodeKind::Class, "math", "rounded");
}

#[test]
fn javascript_and_typescript() {
    for extension in ["js", "ts", "tsx"] {
        check_fixture(extension, NodeKind::Class, "math", "rounded");
    }
}

#[test]
fn rust() {
    check_fixture("rs", NodeKind::Struct, "max", "positive");
}

#[test]
fn go() {
    check_fixture("go", NodeKind::Struct, "math", "rounded");
}

#[test]
fn java() {
    check_fixture("java", NodeKind::Class, "math", "rounded");
}

#[test]
fn c() {
    check_fixture("c", NodeKind::Struct, "math", "rounded");
}
