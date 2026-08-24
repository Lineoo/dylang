let a = 1;

let a = {1};

let a = {
    println::("executing");
    1
};

fn add(a, b) {
    call("add", a, b)
}

// fn 也是糖

let add impl Func {
    args: [/* .. */],
    cmd: [Cmd {
        var: "call",
        args: ["add", "a", "b"],
    }],
};