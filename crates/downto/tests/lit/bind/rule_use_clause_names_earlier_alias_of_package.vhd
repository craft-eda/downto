-- A use clause sees the declarations before it in its region, so it can name
-- an alias of a package declared there (LRM 6.6.2, 12.4); resolving the alias
-- needs only the use clauses before the alias.
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.c21(a) architecture e.vhd
-- CHECK-NEXT: 101..104 c21 -> work.c21@entity
-- CHECK-NEXT: 122..126 work -> work@library
-- CHECK-NEXT: 127..130 p21 -> work.p21@package
-- CHECK-NEXT: 138..140 a1 -> work.c21(a).a1@alias
-- CHECK-NEXT: 161..168 integer -> std.standard.integer@type
-- CHECK-NEXT: 172..173 k -> work.p21.k@constant
-- CHECK-NOT: unresolved
-- FILE: e.vhd
package p21 is
  constant k : integer := 1;
end package;
entity c21 is
end entity;
architecture a of c21 is
  alias a1 is work.p21;
  use a1.all;
  constant c : integer := k;
begin
end architecture;
