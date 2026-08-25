println::("1. Meta Access");

let content;
content impl "Hello, world!";
content impl 3;

assert_eq::(content::<str>, "Hello, world!");
assert_eq::(content::<i64>, 3);

assert_eq::(i64::type, type::type);

// 赋值变量自动实现 TypedVariable 元表
// 内容大概长这样
// TypedVariable {
//    type: i64, // 指示这个变量的类型
// }

// `X` 值（符号）
// `X::<Y>` 值          表达式::<符号> 元表跳转  符号
// `X::Z` 值            表达式::符号   访问     符号 -> 隐式获取
// `X::<Y>::Z` 值       表达式::符号   访问     表   -> 获取
// `X::<Y>::Z::A` 值    表达式::符号   访问     表   -> 获取
// X, Y 来自 当前范围，Z 来自 元表范围

let pi100 = 314;
pi100 impl 32;
assert_eq::(pi100::type, i64);
assert_eq::(pi100::<TypedVariable.type>, i64);
assert_eq::(pi100::<TypedVariable>::type, map);
assert_eq::(pi100::<TypedVariable.type>::type, i64::type);
assert_eq::(pi100::<i64>, 32);

let shotl = pi100::<i64>;
assert_eq::(shotl::type, i64);

assert_eq::(1::type, i64);
assert_eq::(2::value, 2);

println::("2. Block (1)");

let a = 1;

let a = {1};

let a = {
    println::("2.1. In Block Execute");
    1
};

assert_eq::(a::type, i64);
assert_eq::(a::value, 1);

let c;
c impl a;
assert_eq::(c::<type>, a);

let b = a;
assert_eq::(b::type, i64);

let d = call("add", 1, 2);
assert_eq::(d::type, i64);
assert_eq::(d::value, 3);

let s = call("add", a, b);
assert_eq::(s::type, i64);

// println(a);        // a 在编译时作为符号传入，在运行时从符号解析成值传入
// println(a::value); // a 在编译时作为值传入，在运行时不解析（已经是值了）
// println({a});      // 和第一行等价，预先解析为符号
// println(dyn(a));   // 阻止编译时进入，在运行时解析成值传入

// fn add(a, b) {
//     call("add", a, b)
// }

// let prefix;
// prefix impl add::<Func>;


// assert_eq::(prefix(2, 3), 5);

// fn 也是糖

// let add impl Func {
//     args: [/* .. */],
//     cmd: dyn({
//         call("add", a, b);
//     })
// };