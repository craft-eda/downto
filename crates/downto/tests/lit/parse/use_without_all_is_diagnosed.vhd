use a.p;
entity e is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 9..25 Entity e
-- CHECK: input.vhd:7..7: error[DT0101]: expected '.' after package name
