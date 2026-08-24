// 编译器阶段调用
println::("Hello, evaluator!");

let content;
content impl "Hello, world!";
content impl 3;

let foo;
foo impl 31;

// 打印字符串表
assert_eq::(content::<str>, "Hello, world!");
assert_eq::(content::<i64>, 3);

// 类型链
assert_eq::(i64::type, type::type);

// 运行时调用
println("Hello, runtime!");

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
assert_eq::(pi100::<TypedVariable>::type, i64);
assert_eq::(pi100::<TypedVariable>::type::type, i64::type);
assert_eq::(pi100::<i64>, 32);

let shotl = pi100::<i64>;
assert_eq::(shotl::type, i64);