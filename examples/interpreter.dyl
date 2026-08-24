// 编译器阶段调用
println::("Hello, evaluator!");

let content impl "Hello, world!";
content impl 3;
println::(content);

let foo;
let foo impl 31;

// 打印字符串表
println::(<content::str>);
println::(<content::i64>,);

// 类型链
println::(<content::i64>, <foo::i64>, <i64::type>, <type::type>, foo);

// 运行时调用
println("Hello, runtime!");

// 赋值变量自动实现 TypedVariable 元表
// 内容大概长这样
// TypedVariable {
//    type: i64, // 指示这个变量的类型
// }

// `X` 符号 X
// `<X::Y>` 符号 X 跳转到 Y 元表
// `<X::Y>::Z` 符号 X 显式指定在元表 Y 内跳转到 Z 成员
// `<<X::Y>::Z::type>` 跳转 Z 成员的 type 元表（在这里是 Var(type)）
// X, Y 来自 当前范围，Z 来自 元表范围

// 可能采用的新语法，正在评估和 fn-call 的关联
// `X(Y)` 符号 X 跳转到 Y 元表
// `X::Z` 符号 X 隐式查找所有元表内的 Z 成员
// `X(Y)::Z` 符号 X 显式指定在元表 Y 内跳转到 Z 成员
// `X(Y)::Z(type)` 跳转 Z 成员的 type 元表

// `X` 值（符号）
// `X::<Y>` 值          表达式(符号) 元表跳转   符号
// `X::Z` 值            表达式::符号 获取   符号 -> 隐式获取
// `X(Y)::Z` 值         表达式::符号 获取   表   -> 获取
// `(X(Y)::Z)::A` 值    表达式::符号 获取   表   -> 获取
// X, Y 来自 当前范围，Z 来自 元表范围

// `X` 值（符号）
// `X(Y)` 值            表达式(符号) 元表跳转   符号
// `X::Z` 值            表达式::符号 获取   符号 -> 隐式获取
// `X(Y)::Z` 值         表达式::符号 获取   表   -> 获取
// `(X(Y)::Z)::A` 值    表达式::符号 获取   表   -> 获取
// X, Y 来自 当前范围，Z 来自 元表范围

let pi100 = 314 impl 32;
println::(pi100::type, i64); // 都输出 Var(i64)
println::(<pi100::TypedVariable>::type, i64); // 都输出 Var(i64)
println::(<pi100::i64>, 32);

// let ddd impl <pi100::i64>;