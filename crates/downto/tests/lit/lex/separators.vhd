-- RUN: downto lex %s | FileCheck %s
-- Format effectors and no-break space separate tokens; offsets are bytes.
entity e is end;
constant  wide : natural	:= 4;
-- CHECK: Semicolon ;
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: {{[0-9]+}}..{{[0-9]+}} Constant constant
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier wide
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Colon :
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Identifier natural
-- CHECK-NEXT: Whitespace
-- CHECK-NEXT: Assign :=
-- CHECK-NOT: Invalid
