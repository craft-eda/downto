package p is
  type T is range 0 to 7;
  constant c : T := -1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 59..61 Unresolved : T@20
-- CHECK: input.vhd:59..61: error[DT0304]: literal outside subtype range
