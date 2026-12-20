package p is
  type T is range 0 to 9;
  constant a : T := 10;
  constant b : T := (10);
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:59..61: error[DT0304]
-- CHECK-NEXT: input.vhd:83..87: error[DT0304]
