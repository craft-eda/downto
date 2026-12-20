-- STD is an implicit library name (LRM 13.2), so `use std.textio.all`
-- needs no library clause.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 4..7 std -> std@library
-- CHECK-NEXT: 8..14 textio -> std.textio@package
-- CHECK: 103..107 line -> std.textio.line@type
-- FILE: e.vhd
use std.textio.all;
entity e is
end entity;
architecture a of e is
begin
  process is
    variable l : line;
  begin
    wait;
  end process;
end architecture;
