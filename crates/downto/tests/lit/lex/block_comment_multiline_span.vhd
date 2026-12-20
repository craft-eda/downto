/* block
 comment */ entity e is end;
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..20 Comment
-- CHECK-NEXT: 20..21 Whitespace
-- CHECK-NEXT: 21..27 Entity
