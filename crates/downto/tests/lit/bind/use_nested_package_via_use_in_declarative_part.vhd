-- `use work.outer.all` makes the nested package inner visible, so a later
-- `use inner.all` may name it by its simple name (LRM 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: 146..150 work -> work@library
-- CHECK-NEXT: 151..156 outer -> work.outer@package
-- CHECK-NEXT: 168..173 inner -> work.outer.inner@package
-- CHECK-NEXT: 192..195 bit -> std.standard.bit@type
-- CHECK-NEXT: 199..200 c -> work.outer.inner.c@constant
-- CHECK-NOT: error
-- FILE: e.vhd
package outer is
  package inner is
    constant c : bit := '1';
  end package;
end package;
entity e is
end entity;
architecture a of e is
  use work.outer.all;
  use inner.all;
  signal s : bit := c;
begin
end architecture;
