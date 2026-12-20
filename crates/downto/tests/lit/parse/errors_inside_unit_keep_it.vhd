package p is
  constant c : integer := (1 + ;
  signal s : bit;
end package p;
entity e is end;
-- RUN: not downto parse %s 2>&1 | FileCheck %s
-- CHECK: 0..78 Package p
-- CHECK-NEXT: 79..95 Entity e
-- CHECK: input.vhd:44..44: error[DT0101]: expected an expression
-- CHECK-NOT: error
