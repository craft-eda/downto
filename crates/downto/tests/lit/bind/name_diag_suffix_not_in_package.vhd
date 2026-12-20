-- The suffix of an expanded name with a package prefix shall be declared in
-- that package (LRM 8.3); d is declared in neither the outer nor the nested
-- package.
-- RUN: not downto bind --unit work.e e.vhd 2>&1 | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 165..166 e -> work.e@entity
-- CHECK-NEXT: 186..193 integer -> std.standard.integer@type
-- CHECK-NEXT: 197..201 work -> work@library
-- CHECK-NEXT: 202..205 pkg -> work.pkg@package
-- CHECK-NEXT: 206..207 d -> unresolved
-- CHECK-NEXT: 225..232 integer -> std.standard.integer@type
-- CHECK-NEXT: 236..240 work -> work@library
-- CHECK-NEXT: 241..244 pkg -> work.pkg@package
-- CHECK-NEXT: 245..250 inner -> work.pkg.inner@package
-- CHECK-NEXT: 251..252 d -> unresolved
-- CHECK-NEXT: e.vhd:206..207: error[DT0214]: d is not declared in package work.pkg
-- CHECK-NEXT: e.vhd:251..252: error[DT0214]: d is not declared in package inner
-- CHECK-NOT: error
-- FILE: e.vhd
package pkg is
  constant c : integer := 1;
  package inner is
    constant c2 : integer := 2;
  end package;
end package;
entity e is
end entity;
architecture a of e is
  constant k1 : integer := work.pkg.d;
  constant k2 : integer := work.pkg.inner.d;
begin
end architecture;
