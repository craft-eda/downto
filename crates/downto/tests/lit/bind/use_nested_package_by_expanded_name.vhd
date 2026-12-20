-- A use clause prefix may be an expanded name denoting a package nested
-- in another package (LRM 8.3, 12.4).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: 97..101 work -> work@library
-- CHECK-NEXT: 102..107 outer -> work.outer@package
-- CHECK-NEXT: 108..113 inner -> work.outer.inner@package
-- CHECK-NEXT: 143..146 bit -> std.standard.bit@type
-- CHECK-NEXT: 150..151 c -> work.outer.inner.c@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package outer is
  package inner is
    constant c : bit := '1';
  end package;
end package;
use work.outer.inner.all;
entity e is
  port (x : bit := c);
end entity;
