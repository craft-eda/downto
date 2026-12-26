-- A guard condition is an expression of type BOOLEAN; the condition operator
-- is written out where it applies to one of another type (DS-6, DS-9,
-- LRM 9.2.9, 11.2).
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 1: std_ulogic = ieee.std_logic_1164.std_ulogic enumeration ('U', 'X', '0', '1', 'Z', 'W', 'L', 'H', '-') range 'U' to '-'
-- CHECK-NEXT: type 2: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 3: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: boolean = std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port clk : in type 0, unresolved at
-- CHECK-NEXT: port en : in type 0, unresolved at
-- CHECK-NEXT: port s : in type 1, unresolved at
-- CHECK-NEXT: block 1 edge in 0: block guarded by (clk'event and (clk = '1')) : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: block 2 bits in 0: block guarded by (?? en) : type 2 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: block 3 logic in 0: block guarded by ieee.std_logic_1164."??"[ieee.std_logic_1164.std_ulogic return std.standard.boolean](s) : type 4 at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- CHECK-NEXT: block 4 fixed in 0: block guarded by true at
-- CHECK-NEXT: signal guard : type 2, unresolved at
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (clk, en : in bit; s : in std_ulogic);
end entity;
architecture rtl of top is
begin
  edge : block (clk'event and clk = '1') is
  begin
  end block;
  bits : block (en) is
  begin
  end block;
  logic : block (s) is
  begin
  end block;
  fixed : block (bit'('1')) is
  begin
  end block;
end architecture;
