
## Language Spec
There are two types of command in a valid lambda calculus program:
- Assignment
- Expression

### Assignment
An assignment is structured as:
'''
%identifier% = %expression%
'''

### Expression
There are four types of expression
- A bracketed expression (any valid expression between two brackets)
- Identifier
- Function definition
- Function binding

#### Identifier
An identifier is any string of the following characters:
- a-z
- A-Z
- 0-9
- _

#### Function Definition
A function definition has the following structure:
```
%parameter identifier% > %function body expression%
```

#### Function Binding
A function binding is structured as:
```
%function expression% %argument expression%
```

Function bindings are left associative. e.g.
```
a b c == (a b) c
```

Unless the function is made of special characters e.g.
```
a + b - c = + a (- b c)
```

### Special Characters

- `$` the right associative operator, treat the remainder of the expression as a new expression, e.g. `(a b $ c d e) == ((a b) (c d e))`
- `` ` `` the infix operator, move the function immediately after the backtick to the front of the expression, e.g. ``(a b `c d e) == (c (a b) d e)``

These can be combined to form a fairly elegant syntax for right associative binary infix operators, e.g.:

``my_func1 a b c `add$ my_func2 d e f `add$ my_func3 g h i == (add (my_func1 a b c) (add (my_func2 d e f) (my_func3 g h i))``
