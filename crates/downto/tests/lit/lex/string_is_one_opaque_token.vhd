signal s : string := "entity x is end;";
-- RUN: not downto lex %s 2>&1 | FileCheck %s
-- CHECK: 11..17 Identifier
-- CHECK: 18..20 Assign
-- CHECK-NEXT: 20..21 Whitespace
-- CHECK-NEXT: 21..39 Unsupported
-- CHECK-NEXT: 39..40 Semicolon
-- CHECK-NOT: Entity
-- CHECK: input.vhd:21..39: error[DT0001]: strings and extended identifiers are unsupported
