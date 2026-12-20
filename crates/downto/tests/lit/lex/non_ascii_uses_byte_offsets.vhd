entity é is end;
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..6 Entity
-- CHECK-NEXT: 6..7 Whitespace
-- CHECK-NEXT: 7..9 Identifier é
-- CHECK-NEXT: 9..10 Whitespace
-- CHECK-NEXT: 10..12 Is
