mod support;

use rusty_kode::Module;

use support::raw_module_evidence_context;

fn clone_value<T: Clone>(value: &T) -> T {
    value.clone()
}

#[test]
fn consumer_can_carry_one_complete_immutable_raw_module_count_value() {
    let evidence = raw_module_evidence_context();
    let module = Module::new(11, 22, 33, 44, 55, 66, 77);

    assert_eq!(module.loc(), 11, "US1-AS1: {evidence}");
    assert_eq!(module.lloc(), 22, "US1-AS1: {evidence}");
    assert_eq!(module.sloc(), 33, "US1-AS1: {evidence}");
    assert_eq!(module.comments(), 44, "US1-AS1: {evidence}");
    assert_eq!(module.multi(), 55, "US1-AS1: {evidence}");
    assert_eq!(module.blank(), 66, "US1-AS1: {evidence}");
    assert_eq!(module.single_comments(), 77, "US1-AS1: {evidence}");
    assert_eq!(
        module.as_tuple(),
        (11, 22, 33, 44, 55, 66, 77),
        "US1-AS2: {evidence}"
    );
    assert_eq!(
        Module::new(0, 0, 0, 0, 0, 0, 0).as_tuple(),
        (0, 0, 0, 0, 0, 0, 0),
        "US1-AS1: {evidence}"
    );

    let copied = module;
    let cloned = clone_value(&module);
    assert_eq!(copied.as_tuple(), module.as_tuple(), "US1-AS3: {evidence}");
    assert_eq!(cloned.as_tuple(), module.as_tuple(), "US1-AS3: {evidence}");

    assert_eq!(
        module,
        Module::new(11, 22, 33, 44, 55, 66, 77),
        "US1-AS4: {evidence}"
    );
    for different in [
        Module::new(10, 22, 33, 44, 55, 66, 77),
        Module::new(11, 21, 33, 44, 55, 66, 77),
        Module::new(11, 22, 32, 44, 55, 66, 77),
        Module::new(11, 22, 33, 43, 55, 66, 77),
        Module::new(11, 22, 33, 44, 54, 66, 77),
        Module::new(11, 22, 33, 44, 55, 65, 77),
        Module::new(11, 22, 33, 44, 55, 66, 76),
    ] {
        assert_ne!(module, different, "US1-AS4: {evidence}");
    }

    let diagnostic = format!("{module:?}");
    for expected in [
        "Module",
        "loc: 11",
        "lloc: 22",
        "sloc: 33",
        "comments: 44",
        "multi: 55",
        "blank: 66",
        "single_comments: 77",
    ] {
        assert!(
            diagnostic.contains(expected),
            "US1-AS5: {evidence}; missing {expected:?} in {diagnostic:?}"
        );
    }
}
