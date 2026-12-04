//! Crystal identifier and module naming.

use heck::{ToSnakeCase, ToUpperCamelCase};

/// Crystal reserved words. A trailing `_` is appended when a generated
/// identifier would collide with one of these.
pub const KEYWORDS: &[&str] = &[
    "abstract",
    "alias",
    "annotation",
    "as",
    "asm",
    "begin",
    "break",
    "case",
    "class",
    "def",
    "do",
    "else",
    "elsif",
    "end",
    "ensure",
    "enum",
    "extend",
    "false",
    "for",
    "fun",
    "if",
    "in",
    "include",
    "instance_sizeof",
    "is_a?",
    "lib",
    "macro",
    "module",
    "next",
    "nil",
    "nil?",
    "of",
    "offsetof",
    "out",
    "pointerof",
    "private",
    "protected",
    "require",
    "rescue",
    "responds_to?",
    "return",
    "select",
    "self",
    "sizeof",
    "struct",
    "super",
    "then",
    "true",
    "type",
    "typeof",
    "uninitialized",
    "union",
    "unless",
    "until",
    "verbatim",
    "when",
    "while",
    "with",
    "yield",
];

/// Escape a Crystal identifier if it is a reserved word.
pub fn escape(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("{name}_")
    } else {
        name.to_string()
    }
}

/// Crystal module name for a UniFFI namespace (`my_crate` -> `MyCrate`).
pub fn module_name(namespace: &str) -> String {
    namespace.to_upper_camel_case()
}

/// Crystal file base name for a namespace.
pub fn file_stem(namespace: &str) -> String {
    namespace.to_snake_case()
}

/// Crystal type name for a user-defined type (`my_record` -> `MyRecord`).
pub fn type_name(name: &str) -> String {
    name.to_upper_camel_case()
}

/// Crystal method / property name.
pub fn member_name(name: &str) -> String {
    escape(&name.to_snake_case())
}

/// Crystal enum member name (`my_variant` -> `MyVariant`).
pub fn variant_name(name: &str) -> String {
    escape(&name.to_upper_camel_case())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_keywords() {
        assert_eq!(escape("class"), "class_");
        assert_eq!(escape("value"), "value");
    }

    #[test]
    fn names_modules_and_members() {
        assert_eq!(module_name("my_crate"), "MyCrate");
        assert_eq!(file_stem("MyCrate"), "my_crate");
        assert_eq!(member_name("SomeField"), "some_field");
        assert_eq!(variant_name("not_found"), "NotFound");
    }
}
