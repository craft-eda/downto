-- A use clause can name an alias of a package instance declared before it in
-- the same region; the members are seen through that instance (LRM 4.9,
-- 6.6.2, 12.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c22(a) architecture e.vhd
-- CHECK-NEXT: 125..128 c22 -> work.c22@entity
-- CHECK-NEXT: 152..156 work -> work@library
-- CHECK-NEXT: 157..159 gp -> work.gp@package
-- CHECK-NEXT: 173..174 n -> formal work.gp.n@generic
-- CHECK-NEXT: 197..199 ip -> work.c22(a).ip@package-instance
-- CHECK-NEXT: 207..210 ipa -> work.c22(a).ipa@alias
-- CHECK-NEXT: 231..238 integer -> std.standard.integer@type
-- CHECK-NEXT: 242..243 k -> work.c22(a).ip.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package gp is
  generic (n : integer);
  constant k : integer := n;
end package;
entity c22 is
end entity;
architecture a of c22 is
  package ip is new work.gp generic map (n => 1);
  alias ipa is ip;
  use ipa.all;
  constant c : integer := k;
begin
end architecture;
