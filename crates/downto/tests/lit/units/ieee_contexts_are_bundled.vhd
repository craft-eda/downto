-- The standard context declarations of library IEEE (LRM 16.9) are bundled,
-- and reach the packages their use clauses name.
-- RUN: downto units b.vhd s.vhd | FileCheck %s
-- CHECK: bundled ieee.ieee_bit_context
-- CHECK-NEXT: bundled ieee.ieee_std_context
-- CHECK-NEXT: bundled ieee.numeric_bit
-- CHECK-NEXT: bundled ieee.numeric_std
-- CHECK-NEXT: bundled ieee.std_logic_1164
-- CHECK-NEXT: bundled std.standard
-- CHECK-NEXT: bundled std.textio
-- CHECK-NEXT: work.b entity b.vhd
-- CHECK-NEXT: deps ieee.ieee_bit_context
-- CHECK: work.s entity s.vhd
-- CHECK-NEXT: deps ieee.ieee_std_context
-- FILE: b.vhd
library ieee;
context ieee.ieee_bit_context;
entity b is
end;
-- FILE: s.vhd
library ieee;
context ieee.ieee_std_context;
entity s is
end;
