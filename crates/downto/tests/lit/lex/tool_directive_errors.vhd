-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- A grave accent must be followed by an identifier.
` 1 + 2
constant c : natural := 3;
-- CHECK: ToolDirective
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Constant constant
-- CHECK: error[DT0015]: tool directive requires an identifier after '`'
