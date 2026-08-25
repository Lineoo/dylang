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

Man::<Person>::jump(man);

// dyn 用于标记动态解析，会导致 expr 传染

fn echo(a) {
    dyn(a) // 这边使用动态原语导致 1 变成了一个无法在编译器阶段解析的值 
}

let one = echo(1); // echo(1) 整个都被传染为动态解析
// one 失去所有类型保证和常值保证

let one_const impl 1;

println::(dyn(1))   // 动态的值进入 eval 调用会输出 Dyn(Int(1)) 而不是 Int(1)
println::(dyn(one)) // 输出 Dyn(Var("one")) 而不是 Var("one")
println::(dyn(one_const::<i32>)) // 输出 Dyn(MetaTableFetch(Var("one_const"), Var("i32"))) 而不是 Int(1)

// 这边假设一个脏函数 cmp(a, b) 会直接动态解析所有传入的符号
// 接下来演示如何包装这个 cmp 使其静态分析无害化

// 1. 一个函数默认就可以在解释器阶段运行，但功能缺少

fn max(a, b) {
    // a 和 b 是符号，直接传入 cmp 会导致 Expr 动态解析传染让整个表达式被保留到运行时再解析
    if cmp(a, b) == Cmp::Larger {
        a
    } else {
        b
    }
}

// 1 和 2 是常量值，解释器会进入运行运行，但是因为动态分析的缘故会跳过大部分语句
// 大部分语句仍然是运行时才能运行
let c = max(1, 2);
// c 不包含类型保证和常值保证

// 可以通过解析调用直接传入值运行
let g = max::(1, 2);
// 完全等价于 let g = 2;

// 2. 下面则是对应的常量写法

fn max_const(a, b) {
    if cmp(a::value, b::value) == Cmp::Larger { // 直接数值而不是符号，故会完成直接解析
        a
    } else {
        b
    }
}

let d = max_const(1, 2); // 1 和 2 是常量值，这边会直接由解释器运行
// d 包含类型保证和常量保证
assert::(d::type == i32);
assert::(d::value == 2);
let e = max_const(c, d); // 报错，因为符号 c 找不到常量 ::value

fn max_better(a, b) {
    // 在没有常量表的时候选择使用动态分析
    if (!contains::(a, ConstantVariable) || !contains::(b, ConstantVariable)) {
        if cmp(a, b) == Cmp::Larger {   // <- 传染的诱因 cmp(a, b) 解析了符号
            a                           //
        } else {                        // 动态表达式传染的部分
            b                           //
        }                               //
    } else if cmp(a::value, b::value) == Cmp::Larger {
        a
    } else {
        b
    }
}

let f = max_better(g, d);
// 两个符号都包含常量保证，所以这边虽然是普通 call 但是也被分析出了 g 的类型和常量
// 这句话等价于 let j = g;
assert::(f::type == i32);
assert::(f::value == 2);

let w = max_better(c, 2); // 这句话满足第一个 if 分支，于是解析出了一个动态表达式
// w 没有任何保证

// 3. 下面添加类型保证

fn max_best(a, b) {
    assert::(a::type == i32);
    assert::(b::type == i32);
    if (!contains::(a, ConstantVariable) || !contains::(b, ConstantVariable)) {
        let c = if cmp(a, b) == Cmp::Larger {   //
            a                                   //
        } else {                                // 动态表达式传染的部分
            b                                   //
        };                                      //
        @unsafe c impl TypedVariable {
            type: i32
        };
        c // c 仍然是动态的，在栈返回后会被记录成一个运行时的函数调用
    } else if cmp(a::value, b::value) == Cmp::Larger {
        a
    } else {
        b
    }
}

// 有了静态分析友好的函数后写别的函数也就很方便了

fn min(a, b) {
    -max(-a, -b)
}

fn clamp(val, a, b) {
    min(max(val, a), b)
}

// 唯一的问题是编译器可能会为了获取类型信息层层深入到你的基础保证函数（也就是 max）
// 一般情况下这是没什么问题的，但是有些情况可能需要用 dyn + @unsafe 来手动保证加速编译过程

// 编译器面对 dyn 传染是非常保守的，也就是只要不确定就会任由 dyn 传染，留到运行时解决
// 编译器只能在几个控制流原语上阻止 dyn 传染，也就是 if while 这类语句

// eval 调用是用于 eval 有副作用的函数的
// 调用者 函数签名 内部函数
// call  call    call   运行时
// call  call    eval   编译时
// call  eval    call   运行时
// call  eval    eval   运行时 <-
// eval  eval    call   运行时
// eval  eval    eval   取决于更外层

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

// DST 支持

let val = json::{{
    "name": "Foo",
    "age": 20
}};