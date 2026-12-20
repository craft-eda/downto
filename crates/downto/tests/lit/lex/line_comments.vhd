-- line comment
entity e is end; -- trailing
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..15 Comment
-- CHECK-NEXT: 15..16 Whitespace
-- CHECK-NEXT: 16..22 Entity
-- CHECK: 33..44 Comment
