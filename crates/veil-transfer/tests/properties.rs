use proptest::prelude::*;
use veil_transfer::validate_name;

proptest! {
    #[test]
    fn accepted_names_are_single_safe_components(name in ".{0,150}") {
        if validate_name(&name).is_ok() {
            prop_assert!(!name.starts_with('.'));
            prop_assert!(!name.ends_with('.'));
            prop_assert_eq!(std::path::Path::new(&name).components().count(),1);
            prop_assert!(name.is_ascii());
            prop_assert!(!name.contains(['/', '\\', ':']));
        }
    }
}
