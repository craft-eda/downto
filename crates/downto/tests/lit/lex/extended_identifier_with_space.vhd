entity \ext id\ is end;
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..6 Entity
-- CHECK-NEXT: 6..7 Whitespace
-- CHECK-NEXT: 7..15 ExtendedIdentifier \ext id\
-- CHECK-NEXT: 15..16 Whitespace
-- CHECK-NEXT: 16..18 Is
