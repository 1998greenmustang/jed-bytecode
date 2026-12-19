/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

const IDENT = seq(/[A-z]|_/, repeat(/_|[A-z]|[0-9]/));
const ATTRIBUTE = seq(".", /[A-z]|_/, repeat(/_|[A-z]|[0-9]/));
const TYPE_IDENT = seq(/[A-Z]|_/, repeat(/_|\.|[A-z]|[0-9]/));

const STRING = token(
  seq('"', repeat(choice(/[^"\\]/, seq("\\", /./))), '"'),
);
const INT = token(/[+-]?[0-9]([0-9]|_)*/);
const FLOAT = token(seq(INT, ".", INT));

const CONTINUE = token("continue");
const BREAK = token("break");

export default grammar({
  name: "jed",
  reserved: {
    global: ($) => [
      "if",
      "else",
      "include",
      "for",
      "in",
      "return",
      "@",
    ],
  },
  extras: ($) => [/\s|\\\r?\n/, $.comment],
  rules: {
    source_file: ($) => repeat($.statement),
    binaryOp: ($) =>
      choice(
        "+",
        "-",
        "^",
        "&&",
        "&",
        "|",
        "||",
        "%",
        "^",
        "*",
        "**",
        "==",
        "<=",
        ">=",
        "<",
        ">",
        "!=",
        "/",
        "<<",
        ">>",
      ),
    statement: ($) =>
      choice(
        $.include,
        $.assignment,
        $.if,
        $.for,
        seq($.expr, ";"),
        $.return,
        CONTINUE,
        BREAK,
      ),

    block: ($) => seq("{", repeat($.statement), "}"),
    return: ($) => seq("return", $.expr, ";"),
    include: ($) => seq("include", field("name", $.ident), ";"),
    subscript: ($) =>
      seq(
        $.ident,
        "[",
        $.expr,
        optional(seq(":", optional($.expr))),
        optional(seq(":", optional($.expr))),
        "]",
      ),
    assignment: ($) =>
      prec(
        1,
        seq(
          field("name", choice($.subscript, $.ident)),
          optional(seq(":", $.typeIdent)),
          "=",
          choice($.expr, $.function),
          ";",
        ),
      ),
    if: ($) => seq("if", $.expr, $.block, optional(seq("else", $.block))),
    for: ($) => seq("for", $.ident, "in", $.expr, $.block),
    expr: ($) =>
      prec.left(seq(
        choice(
          $.subscript,
          $.unaryExpr,
          $.binaryExpr,
          $.baseExpr,
          $.block,
        ),
        repeat($.callRight),
      )),
    unaryExpr: ($) => seq($.unaryOp, $.baseExpr),
    unaryOp: ($) => choice("!", "~", "..."),
    binaryExpr: ($) => seq($.baseExpr, $.binaryOp, $.expr),
    baseExpr: ($) => choice($.call, $.ident, $.literal, $.internal),

    internal: ($) => seq("@", $.ident),
    literal: ($) =>
      choice($.string, $.number, $.list, $.listConstructor, $.boolean, $.range),
    string: ($) => STRING,
    boolean: ($) => choice("false", "true"),
    number: ($) => choice(INT, FLOAT),
    list: ($) => seq("[", $.expr, repeat(seq(",", $.expr)), optional(","), "]"),
    listConstructor: ($) => seq("[", $.expr, ";", $.expr, "]"),
    range: ($) =>
      seq(
        "[",
        $.expr,
        seq(":", optional($.expr)),
        optional(seq(":", optional($.expr))),
        "]",
      ),
    callable: ($) => choice($.ident, $.function),
    call: ($) => choice($.callNormal, $.callLeft),
    callNormal: ($) =>
      seq(
        field("func", choice($.ident, $.function)),
        "(",
        field(
          "parameters",
          seq(
            optional(seq($.expr, repeat(seq(",", $.expr)))),
            optional(","),
          ),
        ),
        ")",
      ),
    callLeftOp: ($) => "<-",
    callLeft: ($) => seq(choice($.ident, $.function), $.callLeftOp, $.expr),
    callRightOp: ($) => "->",
    callRight: ($) => seq($.callRightOp, choice($.ident, $.function)),

    arg: ($) => seq(field("name", $.ident), ":", field("type", $.typeIdent)),
    function: ($) =>
      seq(
        "(",
        optional(seq($.arg, repeat(seq(",", $.arg)))),
        ")",
        optional(seq(":", field("type", $.typeIdent))),
        $.block,
      ),
    typeIdent: ($) => TYPE_IDENT,
    ident: ($) => seq(IDENT, optional($.attribute)),
    attribute: ($) => seq(".", field("attr", $.ident)),
    comment: ($) => /\/\/.*\n/,
  },
});
