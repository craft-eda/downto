-- A package may be declared inside a package (LRM 4.7), and an expanded name
-- may select through both (LRM 8.3).
-- RUN: downto bind --unit work.e e.vhd | FileCheck %s
-- CHECK: work.e entity e.vhd
-- CHECK-NEXT: work.e(a) architecture e.vhd
-- CHECK-NEXT: 137..138 e -> work.e@entity
-- CHECK-NEXT: 157..164 integer -> std.standard.integer@type
-- CHECK-NEXT: 168..172 work -> work@library
-- CHECK-NEXT: 173..178 outer -> work.outer@package
-- CHECK-NEXT: 179..184 inner -> work.outer.inner@package
-- CHECK-NEXT: 185..186 d -> work.outer.inner.d@constant
-- FILE: e.vhd
package outer is
  package inner is
    constant d : integer := 2;
  end package;
end package;
entity e is
end entity;
architecture a of e is
  constant m : integer := work.outer.inner.d;
begin
end architecture;
