/* entity x is end;
   package y is end; */ entity e is end;
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..43 Comment
-- CHECK-NOT: Package
-- CHECK: 44..50 Entity
-- CHECK-NEXT: 50..51 Whitespace
-- CHECK-NEXT: 51..52 Identifier
