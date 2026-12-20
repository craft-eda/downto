-- A package declared in an architecture can be named by a later use clause
-- of the same declarative part (LRM 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 116..121 inner -> work.e(a).inner@package
-- CHECK-NEXT: 140..143 bit -> std.standard.bit@type
-- CHECK-NEXT: 147..148 c -> work.e(a).inner.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
entity e is
end entity;
architecture a of e is
  package inner is
    constant c : bit := '1';
  end package;
  use inner.all;
  signal s : bit := c;
begin
end architecture;
