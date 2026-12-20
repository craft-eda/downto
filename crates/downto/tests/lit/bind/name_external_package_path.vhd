-- A package pathname @library.package.object names a declaration in a
-- package (LRM 8.7) and resolves like an expanded name.
-- RUN: downto bind --unit work.tb e.vhd | FileCheck %s
-- CHECK: work.tb entity e.vhd
-- CHECK-NEXT: work.tb(a) architecture e.vhd
-- CHECK-NEXT: 100..102 tb -> work.tb@entity
-- CHECK-NEXT: 133..137 work -> work@library
-- CHECK-NEXT: 138..141 pkg -> work.pkg@package
-- CHECK-NEXT: 142..143 c -> work.pkg.c@constant
-- CHECK-NEXT: 146..153 integer -> std.standard.integer@type
-- FILE: e.vhd
package pkg is
  constant c : integer := 5;
end package;
entity tb is
end entity;
architecture a of tb is
  alias ec is << constant @work.pkg.c : integer >>;
begin
end architecture;
