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

let pi100 = 314;
println::(<pi100::TypedVariable>::type, <i64::type>); // 都输出 Var<i64>
