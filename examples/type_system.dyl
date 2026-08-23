// type alias

let Integer impl <i32::Type>;

let Int32 impl <Integer::Type>;

assert(<Integer::Type> == <Int32::Type>);
assert(<i32::Type::Type> == <Type::Type>);

// 左侧是符号，右侧是表达式（符号+元表）

Type impl Type {
    type: Type,
    fields: [Field {
        var: "field",
        type: std::Array<std::Field>,
    }]
};

// structure

let Foo;
Foo impl Type {
    fields: [Field {
        var: "name",
        type: "std::i32",
    }]
};

// struct 语法糖

struct Bar {
    name: i32,
}

