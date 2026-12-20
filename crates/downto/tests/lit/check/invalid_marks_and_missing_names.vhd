package p is
  constant b : boolean := 1;
  constant v : integer := 0;
  constant x : v := 1;
  constant y : integer := missing;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:28..35: error[DT0300]: type is not visible here
-- CHECK-NEXT: input.vhd:86..87: error[DT0301]: expected a type or subtype
-- CHECK-NEXT: input.vhd:120..127: error[DT0206]: name is not visible here
