package p is
  constant a : integer := 2 ** (1 + 1);
  type T is range 0 to 3;
  constant tv : T := 1;
  constant b : integer := 2 ** tv;
  constant c : integer := tv ** 2;
end;
-- RUN: not downto check %s 2>&1 | FileCheck %s
-- CHECK: 39..51 Arithmetic : integer
-- CHECK: input.vhd:129..136: error[DT0302]: no interpretation matches the operand types
-- CHECK-NEXT: input.vhd:164..171: error[DT0302]: no interpretation matches the required types
