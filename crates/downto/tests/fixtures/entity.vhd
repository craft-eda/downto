EnTiTy cpu is end entity;
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..6 Entity
-- CHECK: 7..10 Identifier
-- CHECK: 11..13 Is
-- CHECK: 14..17 End
-- CHECK: 18..24 Entity
-- CHECK: 24..25 Semicolon
