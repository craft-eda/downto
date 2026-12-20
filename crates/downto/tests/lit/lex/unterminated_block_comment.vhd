-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: Entity
-- CHECK: Semicolon
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Comment
-- CHECK-NOT: Entity
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0002]: unterminated delimited comment
entity e is end; /* open
entity f is end;
