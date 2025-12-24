use std::fmt::{Debug, Display};
use std::io::stdin;
use std::rc::Rc;

const RESERVED_SYMBOLS: &[char] = &[ '=', '>', '/', '\\', '(', ')', '$', '`' ];

#[derive(Debug, Clone, PartialEq)]
struct Identifier(String);

#[derive(Debug, Clone, PartialEq)]
enum Expression {
    Identifier(Identifier),
    FunctionDefinition {
        param: Rc<Identifier>,
        body: Rc<Expression>,
    },
    FunctionBinding {
        func: Rc<Expression>,
        arg: Rc<Expression>,
    }
}

impl Identifier {
    pub fn all_special_chars(&self) -> bool {
        self.0.chars().all(|c| !(c.is_alphanumeric() || c == '_'))
    }
}

impl Expression {
    #[allow(unused)]
    pub fn references(&self, ident: &Identifier) -> bool {
        match self {
            Expression::Identifier(identifier) => identifier.0 == ident.0,
            Expression::FunctionDefinition { param: _, body } => body.references(ident),
            Expression::FunctionBinding { func, arg } => func.references(ident) || arg.references(ident),
        }
    }
}

#[derive(Debug, Clone)]
enum Command {
    Expression(Expression),
    Assignment {
        name: Identifier,
        expr: Expression,
    },
}

trait Parseable where Self: Sized {
    fn try_parse(source: &str) -> Option<(Self, &str)>;
}

fn skip_whitespace(source: &str) -> &str {
    &source[
        source.chars().take_while(|c| c.is_whitespace()).count()
        ..
    ]
}

impl Parseable for Identifier {
    fn try_parse(source: &str) -> Option<(Identifier, &str)> {
        let source = skip_whitespace(source);
        
        let not_special_chars = source.chars()
            .map(|c| c.is_alphanumeric() || c == '_')
            .next().unwrap_or_default();

        let identifier = source.chars()
            .take_while(|c| !(c.is_whitespace() || RESERVED_SYMBOLS.contains(c)))
            .take_while(|&c| not_special_chars == (c.is_alphanumeric() || c == '_'))
            .collect::<String>();

        if identifier.is_empty() { return None }

        let source = &source[identifier.len()..];
        Some((Identifier(identifier), source))
    }
}

impl Parseable for Expression {
    fn try_parse(mut source: &str) -> Option<(Expression, &str)> {
        if let Some((param, source)) = Identifier::try_parse(source) {
            let source = skip_whitespace(source);
            if source.starts_with(">") {
                let source = skip_whitespace(&source[1..]);
                let (body, source) = Expression::try_parse(source)?;
                return Some((
                    Expression::FunctionDefinition { param: param.into(), body: body.into() },
                    source
                ))
            }
        }

        let mut expression: Option<Expression> = None;
        source = skip_whitespace(source);

        let mut implicit_right_assoc = false;

        while !source.is_empty() {
            if source.starts_with("//") || source.starts_with(")") { break }

            let mut swap = if source.starts_with("`") {
                source = &source[1..];
                true
            } else {
                false
            };

            let expr = if source.starts_with("(") {
                let (expr, s) = Expression::try_parse(&source[1..])?;
                source = skip_whitespace(s);
                if !source.starts_with(")") { return None }
                source = &source[1..];

                implicit_right_assoc = false;
                expr
            } else if source.starts_with("$") {
                let (expr, s) = Expression::try_parse(&source[1..])?;
                source = s;
                implicit_right_assoc = false;
                expr
            } else if implicit_right_assoc {
                let (expr, s) = Expression::try_parse(&source)?;
                source = s;
                implicit_right_assoc = false;
                expr
            } else {
                let (ident, s) = Identifier::try_parse(source)?;
                source = s;

                let all_special_chars = ident.all_special_chars();
                implicit_right_assoc = all_special_chars && !swap;
                swap |= all_special_chars;

                Expression::Identifier(ident)
            };

            expression = match expression {
                None => Some(expr),
                Some(lhs) => if swap {
                    Some(Expression::FunctionBinding { func: Rc::new(expr), arg: Rc::new(lhs) })
                } else {
                    Some(Expression::FunctionBinding { func: Rc::new(lhs), arg: Rc::new(expr) })
                }
            };

            source = skip_whitespace(source);
        }

        Some((expression?, source))
    }
}

impl Parseable for Command {
    fn try_parse(source: &str) -> Option<(Command, &str)> {
        let source = skip_whitespace(source);

        if let Some((name, source)) = Identifier::try_parse(source) {
            let source = skip_whitespace(source);

            if source.starts_with("=") {
                let source = skip_whitespace(&source[1..]);
                let (expr, source) = Expression::try_parse(source)?;
                return Some((Command::Assignment { name, expr }, source));
            }
        }

        let (expression, source) = Expression::try_parse(source)?;
        let source = skip_whitespace(source);
        if source.starts_with(")") { return None }
        Some((Command::Expression(expression), source))
    }
}

impl Display for Identifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (lb, rb) = if self.all_special_chars() { ("(", ")") } else { ("", "") };
        write!(f, "{lb}{}{rb}", self.0)
    }
}

impl Display for Expression {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expression::Identifier(identifier) => write!(f, "{identifier}"),
            Expression::FunctionDefinition { param, body } => write!(f, "{param}> {body}"),
            Expression::FunctionBinding { func, arg } => {
                let (func_l_bracket, func_r_bracket) = match &**func {
                    Expression::FunctionDefinition { param:_, body:_ } => ("(", ")"),
                    _ => ("", "")
                };

                let (arg_l_bracket, arg_r_bracket) = match &**arg {
                    Expression::Identifier(_) => ("", ""),
                    _ => ("(", ")")
                };

                write!(f, "{func_l_bracket}{func}{func_r_bracket} {arg_l_bracket}{arg}{arg_r_bracket}")
            }
        }
    }
}

impl Display for Command {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Command::Expression(expression) => write!(f, "{expression}"),
            Command::Assignment { name, expr } => write!(f, "{name} = {expr}"),
        }
    }
}

#[derive(Clone)]
enum BindingStack {
    Empty,
    Value {
        ident: Rc<Identifier>,
        expr: Rc<Expression>,
        expr_ctx: Rc<BindingStack>,
        tail: Rc<BindingStack>,
    },
}

impl BindingStack {
    pub fn new() -> Self { Self::Empty }
    
    pub fn push(this: Rc<Self>, name: Rc<Identifier>, expr: Rc<Expression>, context: Rc<BindingStack>) -> Rc<Self> {
        Self::Value {
            ident: name,
            expr: expr,
            expr_ctx: context,
            tail: this,
        }.into()
    }

    pub fn get_by_ident(&self, name: &Identifier) -> Option<(Rc<Expression>, Rc<BindingStack>)> {
        match self {
            BindingStack::Empty => None,
            BindingStack::Value { ident, expr, expr_ctx, tail } => {
                if **ident == *name {
                    Some((expr.clone(), expr_ctx.clone()))
                } else {
                    tail.get_by_ident(name)
                }
            },
        }
    }

    pub fn get_by_expr(&self, expr: &Expression) -> Option<Rc<Identifier>> {
        match self {
            BindingStack::Empty => None,
            BindingStack::Value { ident, expr:e, expr_ctx:_, tail } => {
                if &**e == expr { Some(ident.clone()) }
                else { tail.get_by_expr(expr) }
            },
        }
    }
}

impl Debug for BindingStack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BindingStack::Empty => write!(f, ""),
            BindingStack::Value { ident, expr, expr_ctx:_, tail } => {
                write!(f, "{ident} -> {expr}\n{tail:?}")
            },
        }
    }
}

struct Interpreter {
    binding_stack: Rc<BindingStack>
}

impl Interpreter {
    pub fn new() -> Self {
        Self { binding_stack: BindingStack::new().into() }
    }

    pub fn simplify(&self, expr: Expression) -> (Expression, BindingStack) {
        let (expr, stack) = self.simplify_inner(Rc::new(expr), self.binding_stack.clone());
        ((*expr).clone(), (*stack).clone())
    }

    fn simplify_inner(&self, expr: Rc<Expression>, expr_ctx: Rc<BindingStack>) -> (Rc<Expression>, Rc<BindingStack>) {
        // eprintln!("Simplifying {expr} with context:\n{expr_ctx:#?}");
        match &*expr {
            Expression::Identifier(identifier) => match expr_ctx.get_by_ident(&identifier)
                .or_else(|| self.binding_stack.get_by_ident(&identifier))
            {
                Some((expr, context)) => self.simplify_inner(expr.clone(), context.clone()),
                None => (expr.clone(), expr_ctx.clone())
            },
            Expression::FunctionBinding { func, arg } => {
                let (func, func_ctx) = self.simplify_inner(func.clone(), expr_ctx.clone());
                match &*func {
                    Expression::FunctionDefinition { param, body } => {
                        self.simplify_inner(body.clone(),
                            BindingStack::push(
                                func_ctx,
                                param.clone(), arg.clone(), expr_ctx
                            ) 
                        )
                    },
                    _ => (Rc::new(Expression::FunctionBinding { func: func.clone(), arg: arg.clone() }), func_ctx)
                }
            },
            _ => (expr.clone(), expr_ctx.clone()),
        }
    }

    pub fn bind(&mut self, name: Identifier, expr: Expression) {
        let existing_binding = self.binding_stack.get_by_ident(&name);

        if existing_binding.is_some() {
            #[cfg(feature="allow_rebinding")] {
                eprintln!("--WARNING-- A function called '{name}' is already bound.\n{}\n{}",
                    "If it has been used in a function before this new definition, the old one will be used",
                    "If this function is recursive, it will recurse into the previous definition not the new one"
                );
            }

            #[cfg(not(feature="allow_rebinding"))] {
                eprintln!("`{name}` is already bound as `{}`", existing_binding.unwrap().0);
                eprintln!("Names cannot be rebound without the `allow_rebinding` feature");
                return
            }
        }
        
        self.binding_stack = BindingStack::push(
            self.binding_stack.clone(),
            name.into(), expr.into(), self.binding_stack.clone()
        );
    }
}

fn main() {
    let mut interpreter = Interpreter::new();

    loop {
        let mut line = String::new();

        loop {
            match stdin().lines().flatten().next() {
                Some(s) => {
                    line += &s;
                    if !s.ends_with("\\") { break }
                    line = line.strip_suffix("\\").unwrap().into()
                },
                None => return,
            }
        }

        if let Some((command, _)) = Command::try_parse(&line) {
            match command {
                Command::Expression(expression) => {
                    // print!("{expression}");
                    print!(" => ");

                    match expression {
                        Expression::Identifier(identifier) => {
                            let rhs = interpreter.binding_stack
                                .get_by_ident(&identifier)
                                .map(|(expr, _)| expr.to_string())
                                .unwrap_or_else(|| identifier.to_string());
                            
                            println!("{rhs}");
                            continue
                        },
                        _ => {}
                    }

                    let (expr, _) = interpreter.simplify(expression);

                    let string_repr = interpreter.binding_stack
                        .get_by_expr(&expr)
                        .map(|ident| ident.to_string())
                        .unwrap_or_else(|| expr.to_string());

                    println!("{string_repr}");
                },
                Command::Assignment { name, expr } => interpreter.bind(name, expr),
            }
        }
    }
}
