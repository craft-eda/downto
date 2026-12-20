package p is
  type T is range -10 to 10;
  constant b : T := -11;
  constant d : T := 10 + 1;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: input.vhd:{{[0-9]+}}..{{[0-9]+}}: error[DT0304]: literal outside subtype range
