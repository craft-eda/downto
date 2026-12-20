-- RUN: downto lex %s | FileCheck %s
-- Tool directives occupy the rest of their line and are trivia.
`if TOOL_TYPE = "SIMULATION" then
constant sim : boolean := true;
  `warning "synthesis path disabled"
`end if
-- CHECK: ToolDirective
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Constant constant
-- CHECK: Semicolon ;
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: ToolDirective
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: ToolDirective
-- CHECK-NOT: StringLiteral
