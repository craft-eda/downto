package p is
  type T is range 5 to 1;
  constant c : T := 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:59..60: error[DT0304]: literal outside subtype range
