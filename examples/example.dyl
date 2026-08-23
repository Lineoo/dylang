// Dylang 的设计是基于解释器阶段和断言的

let a = 1;

// 每一个字段都包含了独特的元数据表，在解释器阶段可以完全访问
// :: 双冒号是元访问符，指示这个访问发生在元表上而非这个数据本身

assert(a::var == "a");
assert(a::scope == ".init");
assert(a::type == "std::i32");
assert(a::value == 1);

// struct 可以设置一个结构体

struct Person {
    name: &str,
    age: u32,
}

// 注意到没有生命周期修饰，我们来写一个悬垂引用

let out;
{
    let s = String::from_str("Old guy");
    out = Person {
        name: &s[..],
        age: 339
    };

    assert(s::valid);
    assert(out.name::valid);
    assert(out.name::type == "std::ref::<std::str>")
    assert(out.name::ref_valid);

    assert(s::ref_by == [out.name::var]);

    drop(s); // s::valid = false; out.name::ref_valid = false;

    assert(!s::valid);
    assert(out.name::valid);
    assert(!out.name::ref_valid)
}

print(out.age); // 合法
print(out.name); // 内部自动调用解引用 -> ref_valid 不通过，无法解引用

// 可以刻意制造 OB，需要 unsafe 操作令牌

@unsafe out.name::ref_valid = true;

print(out.name); // 可以通过

// 元表本身也是类型化的

@unsafe struct CommonVariable {
    type: &str,
    var: &str,
    type: &str,
}

@unsafe struct LitrualVariable {
    value: T,
}

// 可以自己定义元表并附加到变量上

struct HelloWorldVariable {
    name: &str,
}

let b;
b = 20;
b impl HelloWorldVariable {
    name: "Hello, World"
};

// 也可简写

let b = 20 impl HelloWorldVariable {
    name: "Hello, World"
};

// 目标是解释器阶段就增加足够多的功能，但是需要注意运行时能力
// 底层主要提供这些功能：变量记录，维护一张元表集；别的都依赖标准库实现

// 没有 LitrualVariable 因为是运行时的

let in = std::input().readline().unwrap();

// trait 写法

struct Person {
    fn jump(&self); // jump: fn(&Person)
}

struct Man {
    name: &str
}

Man impl Person {
    fn jump(&self) {
        print(f"jump! {self.name}");
    }
};

// struct 和 fn 都是语法糖（函数、类型一等公民）

let man = Man { name: "john"};
man::jump();

// 完全限定语法（通过符号跳转元表本身，而不是跳转元表内匹配的符号成员）

Man(Person)::jump(man);

// 一个函数除了有运行时部分还有解释器部分

fn add(a: i32, b: i32): i32 {
    call("add", a, b)
} ::(a: Constant<i32>, b: Constant<i32>): Constant<i32> {
    call::("add", a::value, b::value)
}

// fn 也是糖

let add impl Func {
    args: [/* .. */],
    cmd: [Cmd {
        var: "call",
        args: ["add", "a", "b"],
    }],
};

// 运行时调用

let c = add(a, b);

// 解释器调用

let c impl add::(a, b);

// trait 链只传递一层

struct Entity {
    // ...
}

struct Person {
    fn jump(&self), // jump: fn(&Person)
}

struct Man {
    name: &str
}

Person impl Entity {
    // ...
};

Man impl Person {
    fn jump(&self) {
        print(f"jump! {self.name}");
    }
};

// 这里 `Man` 不实现 `Entity`
// 可以这样继承 `Person` 的实现

Man impl Person(Entity);

Man::jump(man)
Man(Person)::jump(man);