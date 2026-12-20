package defs is
  constant k : integer := 1;
end;
use work.defs.all;
package user is
  constant k : integer := 2;
  constant m : integer := k;
end;
-- RUN: downto check %s | FileCheck %s
-- CHECK: 42..43 Literal : integer
-- CHECK-NEXT: 111..112 Literal : integer
-- CHECK-NEXT: 140..141 Reference : integer
