EnTiTy cpu is end entity;
-- RUN: downto lex %s | FileCheck %s
-- CHECK: 0..6 Entity EnTiTy
-- CHECK: 7..10 Identifier cpu
-- CHECK: 11..13 Is is
-- CHECK: 14..17 End end
-- CHECK: 18..24 Entity entity
-- CHECK: 24..25 Semicolon ;
