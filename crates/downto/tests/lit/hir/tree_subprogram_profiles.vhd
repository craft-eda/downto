-- A subprogram's profile is in the item tree: each parameter's class, mode,
-- name and type mark path, and a function's result type mark path.
-- Constraints are not part of a mark; a mark that is not a simple or
-- selected name has no path (shown as ?).
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 function f return ieee.std_logic_1164.std_ulogic [mark ieee.std_logic_1164.std_ulogic]
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant a in : (subtype work.types.word) [mark work.types.word] [name 1 of 2]
-- CHECK-NEXT: 1 constant b in : (subtype work.types.word) [mark work.types.word] [name 2 of 2]
-- CHECK-NEXT: 2 signal s out : (subtype bit) [mark bit]
-- CHECK-NEXT: 1 procedure q
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 variable v inout : (subtype integer (range (to 0 7))) [mark integer]
-- CHECK-NEXT: 1 constant x in : (subtype bit_vector (index (downto 3 0))) [mark bit_vector]
-- CHECK-NEXT: 2 constant y in : (subtype (attribute t base)) [mark ?]
-- CHECK-NEXT: 2 procedure none
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  function f (constant a, b : in work.types.word; signal s : out bit) return ieee.std_logic_1164.std_ulogic;
  procedure q (variable v : inout integer range 0 to 7; x : bit_vector(3 downto 0); y : t'base);
  procedure none;
end package;
