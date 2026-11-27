Coding Standards

Hard Rules

1. NO COMMENTS - Zero comments of any kind (no doc comments, no inline comments, no explanatory comments)
2. Empty lines between functions/methods/structs - Always one blank line separating top-level items
3. No empty lines inside functions - Code within function bodies should be compact with no blank lines
4. No empty lines inside structs/enums - Field declarations should be compact
5. Exception: Tests follow Given-When-Then pattern with blank lines separating each section

Examples

CORRECT:

pub struct Foo {
    pub field1: String,
    pub field2: i32,
}

impl Foo {
    pub fn new() -> Self {
        let x = 1;
        let y = 2;
        Self {
            field1: String::new(),
            field2: x + y,
        }
    }

    pub fn method(&self) -> i32 {
        self.field2
    }
}

pub fn helper() -> i32 {
    42
}

#[test]
fn test_something() {
    let value = "input";
    let ctx = Context::parse(value).unwrap();

    assert_eq!(ctx.field, "expected");
}

INCORRECT:

pub struct Foo {
    pub field1: String,

    pub field2: i32,
}

impl Foo {
    pub fn new() -> Self {
        let x = 1;

        let y = 2;

        Self {
            field1: String::new(),
            field2: x + y,
        }
    }
    pub fn method(&self) -> i32 {
        self.field2
    }
}
pub fn helper() -> i32 {
    42
}
