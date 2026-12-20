package p is
  constant a : integer := 1 + 2 * 3;
  constant b : integer := (4 - 1) mod 2;
  constant c : integer := abs (-5);
  constant d : integer := 2 ** 3;
  constant e : integer := a + b;
  constant f : integer := -a rem 3 / 2;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 39..48 Arithmetic : integer
-- CHECK-NEXT: 76..89 Arithmetic : integer
-- CHECK-NEXT: 117..125 Arithmetic : integer
-- CHECK-NEXT: 153..159 Arithmetic : integer
-- CHECK-NEXT: 187..192 Arithmetic : integer
-- CHECK-NEXT: 220..232 Arithmetic : integer
