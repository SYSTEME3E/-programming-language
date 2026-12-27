# EK 0.4 Language Guide

This guide describes what the EK 0.4 interpreter does today. EK is experimental.
Every `ek` code block in this file is run by `tests/docs.rs`.

## 1. Source files

- Source files use the `.ek` extension.
- One statement per line, or several separated by `;`.
- Comments start with `//` and run to the end of the line.
- Identifiers use ASCII letters, digits and `_`, and cannot start with a digit.
  Strings may contain any Unicode text.
- Keywords: `let`, `var`, `print`, `if`, `else`, `while`, `for`, `in`, `fn`,
  `return`, `true`, `false`, `null`. They are reserved and cannot be used as names.

An expression can continue on the next line only inside `()` or `[]`.

```ek
let numbers = [
    10,
    20,
]
print (numbers[0] +
    numbers[1])
```

The opening `{` of a block stays on the same line as its statement.

## 2. Types

| Type   | Examples                  |
|--------|---------------------------|
| number | `42`, `3.5`               |
| string | `"hello"`                 |
| bool   | `true`, `false`           |
| null   | `null`                    |
| array  | `[1, "two", [3]]`, `[]`   |

- All numbers are 64-bit floating point. Integers lose precision above 2^53.
- `.5` and `5.` are not valid numbers.
- String escapes: `\n`, `\t`, `\"`, `\\`. Any other `\x` gives `x`.

```ek
print 7 / 2          // 3.5
print "a\tb"
print [1, "two", [3], null]
```

## 3. Variables and scopes

`let` creates a variable that cannot change. `var` creates one that can.
A value is required.

```ek
let name = "EK"
var count = 0
count = count + 1
print name + " " + count
```

- A name cannot be declared twice in the same scope.
- Blocks of `if`, `while` and `for` create a new scope. An inner variable may
  hide an outer one.

```ek
let a = 1
if true {
    let a = 2
    print a      // 2
}
print a          // 1
```

## 4. Operators

From lowest to highest priority. Operators of the same level are applied left to right.

| Level | Operators            | Operands                  |
|-------|----------------------|---------------------------|
| 1     | `\|\|`               | bool                      |
| 2     | `&&`                 | bool                      |
| 3     | `==` `!=`            | any                       |
| 4     | `<` `<=` `>` `>=`    | numbers                   |
| 5     | `+` `-`              | numbers (`+` also joins)  |
| 6     | `*` `/` `%`          | numbers                   |
| 7     | unary `-` `!`        | number, bool              |

- `+` adds two numbers. In every other case it joins the text of both values.
  It works left to right: `1 + 2 + "a"` is `3a`.
- Values of different types are never equal. Arrays are compared element by element.
- `/` and `%` by zero are errors.
- `&&` and `||` skip the right side when the left side decides the result.
- There is no automatic conversion to bool.

```ek
print 2 + 3 * 4          // 14
print (2 + 3) * 4        // 20
print 1 + 2 + "a"        // 3a
print 1 == "1"           // false
print false && unknown   // false
```

## 5. Arrays and strings

Indexes start at 0 and must be non-negative integers. An index out of bounds is an error.

```ek
var scores = [5, 10, 15]
scores[1] = 50
print scores[1]
print [[1, 2], [3]][0][1]
print "été"[0]
```

- Assigning an array to another variable copies it.
- Only one level can be assigned: `a[0] = 1` works, `a[0][0] = 1` does not.
- Elements of a `let` array cannot change.
- Strings can be read by index but not modified.

```ek
var a = [1]
var b = a
b[0] = 9
print a      // [1]
```

## 6. Conditions and loops

The condition must be a bool. Parentheses are optional.

```ek
let n = 2
if n == 1 {
    print "one"
} else if n == 2 {
    print "two"
} else {
    print "many"
}

var i = 0
while i < 3 {
    i = i + 1
}

for item in [1, 2, 3] {
    print item
}

for letter in "EK" {
    print letter
}
```

- `for` accepts an array or a string. The loop variable cannot be modified.
- A `while` loop stops with an error after 1,000,000 iterations.
- There is no `break` or `continue`.

## 7. Functions

```ek
fn add(a, b) {
    return a + b
}

fn factorial(n) {
    if n <= 1 { return 1 }
    return n * factorial(n - 1)
}

print add(2, 3)
print factorial(5)
```

- A function must be declared before the line that calls it is executed.
- The number of arguments must match the number of parameters.
- Parameters cannot be modified.
- Without `return`, or with `return` alone, the result is `null`.
- `return` outside a function is an error.
- A function sees its parameters, its own variables and global variables.
  It can modify a global `var`. It never sees the caller's local variables.
- There are no closures. A function declared inside a block or another function
  does not see the local variables around it.
- Function names are global, and each can be declared only once.
- Functions are not values: they cannot be stored in variables.
- At most 1,000 calls can be nested.

```ek
var total = 0
fn add_to_total(n) {
    total = total + n
}
add_to_total(5)
print total      // 5
```

## 8. Limits

| Limit                                          | Value     |
|------------------------------------------------|-----------|
| Nesting (blocks, parentheses, unary operators) | 200       |
| Operators and indexings in one statement       | 1,000     |
| Nested function calls                          | 1,000     |
| Iterations of one `while` loop                 | 1,000,000 |

## 9. Command line

`ek run <file.ek>` executes a program. `ek check <file.ek>` only checks its syntax.

| Exit code | Meaning               |
|-----------|-----------------------|
| 0         | success               |
| 1         | runtime error         |
| 2         | incorrect usage       |
| 3         | file cannot be read   |
| 4         | lexer or syntax error |

## Known limits

- No modules, objects, maps or standard library functions.
- No bytecode, virtual machine, `.ekb` or `.eke` format.
