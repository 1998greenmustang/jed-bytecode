"if" @keyword
"else" @keyword
"include" @keyword
"for" @keyword
"in" @keyword
"return" @keyword
"@" @keyword
(callNormal func: (ident (attribute attr: (ident) @function.method)))
(callNormal func: (ident) @function)
(internal) @constant
(typeIdent) @type
(number) @number
(assignment name: (ident) (function)) @function
(assignment name: (ident)) @variable
(callLeftOp) @operator
(callRightOp) @operator
(binaryOp) @operator
(unaryOp) @operator
(comment) @comment
(boolean) @constant
(string) @string
[
  "("
  ")"
  "{"
  "}"
  "["
  "]"
] @punctuation.bracket

[
  ","
  ";"
] @punctuation.delimiter
