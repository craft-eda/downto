package p is
  constant hi : integer := 9223372036854775807;
  constant lo : integer := -9223372036854775808;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 40..59 Literal : integer
-- CHECK-NEXT: 88..108 Arithmetic : integer
