signal s : string := "entity x is end;";
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 11..17 Identifier string
-- CHECK: 18..20 Assign
-- CHECK-NEXT: 20..21 Whitespace
-- CHECK-NEXT: 21..39 StringLiteral "entity x is end;"
-- CHECK-NEXT: 39..40 Semicolon
-- CHECK-NOT: Entity
