-- A nonobject alias may denote a type or a declaration in a package
-- (LRM 6.6.3); uses of the alias denote the alias.
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 99..100 e -> work.e@entity
-- CHECK-NEXT: 117..120 bit -> std.standard.bit@type
-- CHECK-NEXT: 135..139 work -> work@library
-- CHECK-NEXT: 140..143 pkg -> work.pkg@package
-- CHECK-NEXT: 144..145 y -> work.pkg.y@constant
-- CHECK-NEXT: 160..161 b -> work.e(a).b@alias
-- CHECK-NEXT: 178..185 integer -> std.standard.integer@type
-- CHECK-NEXT: 189..190 x -> work.e(a).x@alias
-- FILE: e.vhd
package pkg is
  constant y : integer := 1;
end package;
entity e is
end entity;
architecture a of e is
  alias b is bit;
  alias x is work.pkg.y;
  signal s : b;
  constant k : integer := x;
begin
end architecture;
