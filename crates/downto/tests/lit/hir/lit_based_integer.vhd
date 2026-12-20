-- Based integer literals decode to their value; underscores and an exponent are allowed.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 constant a : (subtype integer) := 4294967295
-- CHECK-NEXT: 1 constant b : (subtype integer) := 10
-- CHECK-NEXT: 2 constant c : (subtype integer) := 511
-- CHECK-NEXT: 3 constant d : (subtype integer) := 3840
-- CHECK-NEXT: 4 constant e : (subtype integer) := 255
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  constant a : integer := 16#FFFF_FFFF#;
  constant b : integer := 2#1010#;
  constant c : integer := 8#777#;
  constant d : integer := 16#F#E2;
  constant e : integer := 16#ff#;
end package;
