package p is
  type T is range 0 to 7;
  constant c : T := 8;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 59..60 Unresolved : T@20
-- CHECK: input.vhd:59..60: error[DT0304]: literal outside subtype range
